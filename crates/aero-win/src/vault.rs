//! Cofre de senhas: criptografia DPAPI (usuário atual) e confirmação Windows Hello.
//!
//! - O texto puro nunca é gravado em disco, JSON, SQLite ou log.
//! - `CryptProtectData`/`CryptUnprotectData` usam escopo do usuário Windows + entropia fixa do Aero.
//! - Antes de revelar ou copiar uma senha, o Aero exige confirmação via `UserConsentVerifier`
//!   (Windows Hello/PIN). Sem Windows Hello configurado, usa o diálogo de credenciais do
//!   Windows e valida a senha com `LogonUserW`; se a conta for somente PIN/sem senha, a
//!   operação é negada em vez de liberar a senha.

use aero_core::VaultPayload;
use anyhow::{anyhow, Context, Result};
use windows::core::{w, HSTRING, PCWSTR, PWSTR};
use windows::Security::Credentials::UI::{
    UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
};
use windows::Win32::Foundation::{
    CloseHandle, GlobalFree, HANDLE, HGLOBAL, HLOCAL, HWND,
};
use windows::Win32::Security::Credentials::{
    CredUIPromptForWindowsCredentialsW, CredUnPackAuthenticationBufferW, CREDUI_INFOW,
    CRED_PACK_PROTECTED_CREDENTIALS, CREDUIWIN_ENUMERATE_CURRENT_USER, CREDUIWIN_GENERIC,
};
use windows::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
};
use windows::Win32::Security::{LogonUserW, LOGON32_LOGON_INTERACTIVE, LOGON32_PROVIDER_DEFAULT};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const ENTROPY: &[u8] = b"AeroCofreDPAPI-v1";
const CF_UNICODETEXT_FORMAT: u32 = 13;

pub fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: ENTROPY.len() as u32,
        pbData: ENTROPY.as_ptr() as *mut u8,
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            w!("Aero cofre de senhas"),
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .context("Falha ao proteger a senha com Windows DPAPI")?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = windows::Win32::Foundation::LocalFree(Some(HLOCAL(out.pbData as *mut _)));
        Ok(bytes)
    }
}

pub fn dpapi_unprotect(cipher: &[u8]) -> Result<Vec<u8>> {
    if cipher.is_empty() {
        return Err(anyhow!("Blob DPAPI vazio"));
    }
    let input = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let entropy = CRYPT_INTEGER_BLOB {
        cbData: ENTROPY.len() as u32,
        pbData: ENTROPY.as_ptr() as *mut u8,
    };
    let mut out = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            Some(&entropy),
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
        .context("Falha ao desproteger a senha com Windows DPAPI")?;
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        let _ = windows::Win32::Foundation::LocalFree(Some(HLOCAL(out.pbData as *mut _)));
        Ok(bytes)
    }
}

pub fn encrypt_payload(payload: &VaultPayload) -> Result<Vec<u8>> {
    dpapi_protect(&payload.to_json_bytes())
}

pub fn decrypt_payload(blob: &[u8]) -> Result<VaultPayload> {
    let plain = dpapi_unprotect(blob)?;
    VaultPayload::from_json_bytes(&plain).ok_or_else(|| anyhow!("Conteúdo do cofre inválido"))
}

fn hello_disponivel() -> bool {
    let Ok(op) = UserConsentVerifier::CheckAvailabilityAsync() else {
        return false;
    };
    match op.join() {
        Ok(disp) => disp == UserConsentVerifierAvailability::Available,
        Err(_) => false,
    }
}

/// Pede confirmação do usuário via Windows Hello/PIN; se o Hello não estiver
/// configurado neste usuário, usa o diálogo de segurança do Windows e valida
/// a senha com `LogonUserW`.
pub fn confirmar_identidade(hwnd: HWND, motivo: &str) -> Result<bool> {
    if hello_disponivel() {
        let op = UserConsentVerifier::RequestVerificationAsync(&HSTRING::from(motivo))
            .map_err(|e| anyhow!("Windows Hello indisponível: {e}"))?;
        let resultado = op
            .join()
            .map_err(|e| anyhow!("Confirmação do Windows Hello falhou: {e}"))?;
        return Ok(resultado == UserConsentVerificationResult::Verified);
    }
    confirmar_com_senha_windows(hwnd, motivo)
}

fn confirmar_com_senha_windows(hwnd: HWND, motivo: &str) -> Result<bool> {
    let msg: Vec<u16> = motivo.encode_utf16().chain(std::iter::once(0)).collect();
    let titulo: Vec<u16> = "Aero — confirmação necessária"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let info = CREDUI_INFOW {
        cbSize: std::mem::size_of::<CREDUI_INFOW>() as u32,
        hwndParent: hwnd,
        pszMessageText: PCWSTR(msg.as_ptr()),
        pszCaptionText: PCWSTR(titulo.as_ptr()),
        hbmBanner: Default::default(),
    };
    let mut auth_pkg = 0u32;
    let mut out_buf: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut out_size = 0u32;
    let mut save = windows::core::BOOL(0);
    let rc = unsafe {
        CredUIPromptForWindowsCredentialsW(
            Some(&info),
            0,
            &mut auth_pkg,
            None,
            0,
            &mut out_buf,
            &mut out_size,
            Some(&mut save),
            CREDUIWIN_GENERIC | CREDUIWIN_ENUMERATE_CURRENT_USER,
        )
    };
    if rc != 0 || out_buf.is_null() || out_size == 0 {
        return Ok(false);
    }

    let mut user = vec![0u16; 256];
    let mut user_len = user.len() as u32;
    let mut domain = vec![0u16; 256];
    let mut domain_len = domain.len() as u32;
    let mut pass = vec![0u16; 256];
    let mut pass_len = pass.len() as u32;
    let unpacked = unsafe {
        CredUnPackAuthenticationBufferW(
            CRED_PACK_PROTECTED_CREDENTIALS,
            out_buf,
            out_size,
            Some(PWSTR(user.as_mut_ptr())),
            &mut user_len,
            Some(PWSTR(domain.as_mut_ptr())),
            Some(&mut domain_len),
            Some(PWSTR(pass.as_mut_ptr())),
            &mut pass_len,
        )
    };
    unsafe { CoTaskMemFree(Some(out_buf)) };
    if unpacked.is_err() {
        pass.fill(0);
        return Ok(false);
    }
    if user_len > 0 {
        user[user_len as usize - 1] = 0;
    }
    if domain_len > 0 {
        domain[domain_len as usize - 1] = 0;
    }
    if pass_len > 0 {
        pass[pass_len as usize - 1] = 0;
    }

    let mut token = HANDLE::default();
    let valid = unsafe {
        LogonUserW(
            PCWSTR(user.as_ptr()),
            PCWSTR(domain.as_ptr()),
            PCWSTR(pass.as_ptr()),
            LOGON32_LOGON_INTERACTIVE,
            LOGON32_PROVIDER_DEFAULT,
            &mut token,
        )
        .is_ok()
    };
    if valid {
        unsafe {
            let _ = CloseHandle(token);
        }
    }
    pass.fill(0);
    Ok(valid)
}

/// Copia texto Unicode para a área de transferência do Windows (sem devolvê-lo ao JS da casca).
pub fn copiar_para_area_transferencia(hwnd: HWND, texto: &str) -> Result<()> {
    let wide: Vec<u16> = texto.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes)
            .map_err(|e| anyhow!("GlobalAlloc falhou: {e}"))?;
        let ptr = GlobalLock(HGLOBAL(hmem.0));
        if ptr.is_null() {
            let _ = GlobalFree(Some(hmem));
            return Err(anyhow!("GlobalLock falhou"));
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, bytes);
        let _ = GlobalUnlock(HGLOBAL(hmem.0));
        OpenClipboard(Some(hwnd)).map_err(|e| anyhow!("OpenClipboard falhou: {e}"))?;
        let res = (|| -> Result<()> {
            EmptyClipboard().map_err(|e| anyhow!("EmptyClipboard falhou: {e}"))?;
            SetClipboardData(CF_UNICODETEXT_FORMAT, Some(HANDLE(hmem.0)))
                .map_err(|e| anyhow!("SetClipboardData falhou: {e}"))?;
            Ok(())
        })();
        let _ = CloseClipboard();
        if res.is_err() {
            let _ = GlobalFree(Some(hmem));
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_ida_e_volta_sem_texto_puro() {
        let payload = VaultPayload::new("joao@exemplo.com", "S3nh@-super-secreta-ç");
        let blob = encrypt_payload(&payload).unwrap();
        assert!(!blob.is_empty());
        assert!(!blob
            .windows(payload.senha.len())
            .any(|w| w == payload.senha.as_bytes()));
        let aberto = decrypt_payload(&blob).unwrap();
        assert_eq!(aberto, payload);
    }

    #[test]
    fn blob_corrompido_falha_ao_desproteger() {
        let mut blob = dpapi_protect(b"conteudo").unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 0xFF;
        assert!(dpapi_unprotect(&blob).is_err());
        assert!(dpapi_unprotect(&[]).is_err());
    }
}
