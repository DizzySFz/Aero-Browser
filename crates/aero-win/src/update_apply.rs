//! Instalação da atualização local verificada (M5).
//!
//! A verificação (tamanho, "MZ", SHA-256 e Ed25519 opcional) fica em
//! `aero_core::update`. Aqui só ficam os arquivos: ler o pacote e trocar o
//! executável. O Windows permite renomear um .exe em execução, então o atual vira
//! `aero.old.exe`, o novo assume `aero.exe` e o antigo é apagado na próxima abertura.

use aero_core::update::{verificar_pacote, PacoteVerificado, CHAVE_PUBLICA_ATUALIZACAO};
use std::path::{Path, PathBuf};

fn lateral(path: &Path, ext: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(ext);
    PathBuf::from(s)
}

/// Lê `arquivo.exe`, `arquivo.exe.sha256` e (se houver) `arquivo.exe.sig` e confere.
pub fn preparar(path: &Path) -> Result<(Vec<u8>, PacoteVerificado), String> {
    let meta = std::fs::metadata(path).map_err(|_| "Não foi possível ler o arquivo escolhido.".to_string())?;
    if meta.len() > aero_core::update::TAMANHO_MAX as u64 {
        return Err("O arquivo não tem o tamanho de um executável do Aero.".into());
    }
    let exe = std::fs::read(path).map_err(|_| "Não foi possível ler o arquivo escolhido.".to_string())?;
    let hash = std::fs::read_to_string(lateral(path, ".sha256")).ok();
    let sig = std::fs::read(lateral(path, ".sig")).ok();
    let chave = CHAVE_PUBLICA_ATUALIZACAO;
    let pacote = verificar_pacote(&exe, hash.as_deref(), sig.as_deref(), chave.as_ref())?;
    Ok((exe, pacote))
}

fn antigo_de(alvo: &Path) -> PathBuf {
    alvo.with_file_name("aero.old.exe")
}

/// Instala o pacote em `alvo` (normalmente o próprio `aero.exe` em execução).
/// Reconfere tudo antes de tocar em qualquer arquivo e desfaz se algo falhar.
pub fn instalar(path: &Path, alvo: &Path) -> Result<PacoteVerificado, String> {
    let (exe, pacote) = preparar(path)?;
    if let Ok(atual) = std::fs::read(alvo) {
        if aero_core::update::sha256_hex(&atual) == pacote.sha256_hex {
            return Err("Este arquivo já é a versão instalada do Aero.".into());
        }
    }
    let dir = alvo.parent().ok_or("Pasta de instalação inválida.")?;
    let tmp = dir.join("aero.update.tmp");
    let antigo = antigo_de(alvo);
    std::fs::write(&tmp, &exe)
        .map_err(|_| "Sem permissão para gravar na pasta do Aero.".to_string())?;
    // O arquivo gravado precisa ser idêntico ao verificado.
    match std::fs::read(&tmp) {
        Ok(gravado) if aero_core::update::sha256_hex(&gravado) == pacote.sha256_hex => {}
        _ => {
            let _ = std::fs::remove_file(&tmp);
            return Err("A cópia gravada não confere com o pacote verificado.".into());
        }
    }
    let _ = std::fs::remove_file(&antigo);
    if let Err(_) = std::fs::rename(alvo, &antigo) {
        let _ = std::fs::remove_file(&tmp);
        return Err("Não foi possível trocar o executável. Feche as outras janelas do Aero e tente de novo.".into());
    }
    if let Err(_) = std::fs::rename(&tmp, alvo) {
        let _ = std::fs::rename(&antigo, alvo);
        let _ = std::fs::remove_file(&tmp);
        return Err("Falha ao colocar a nova versão; a versão atual foi mantida.".into());
    }
    Ok(pacote)
}

/// Apaga o `aero.old.exe` deixado por uma atualização anterior (melhor esforço).
pub fn limpar_antigo(alvo: &Path) {
    let antigo = antigo_de(alvo);
    if antigo.exists() {
        let _ = std::fs::remove_file(antigo);
    }
    let _ = std::fs::remove_file(alvo.with_file_name("aero.update.tmp"));
}

/// Seletor nativo para escolher o executável da nova versão.
pub fn escolher_pacote(hwnd: windows::Win32::Foundation::HWND) -> Option<PathBuf> {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };
    let mut buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Executável do Aero (*.exe)\0*.exe\0\0".encode_utf16().collect();
    let title: Vec<u16> = "Escolha o novo aero.exe (com o arquivo .sha256 ao lado)\0"
        .encode_utf16()
        .collect();
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = PCWSTR(filter.as_ptr());
        ofn.nFilterIndex = 1;
        ofn.lpstrFile = PWSTR(buf.as_mut_ptr());
        ofn.nMaxFile = buf.len() as u32;
        ofn.lpstrTitle = PCWSTR(title.as_ptr());
        ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..len]);
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use aero_core::update::{sha256_hex, TAMANHO_MIN};

    fn exe_falso(marca: u8) -> Vec<u8> {
        let mut v = vec![marca; TAMANHO_MIN + 64];
        v[0] = b'M';
        v[1] = b'Z';
        v
    }

    #[test]
    fn instala_troca_e_recusa_sem_hash() {
        let dir = std::env::temp_dir().join(format!("aero-upd-teste-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let alvo = dir.join("aero.exe");
        std::fs::write(&alvo, exe_falso(1)).unwrap();
        let novo = dir.join("aero-novo.exe");
        let bytes = exe_falso(2);
        std::fs::write(&novo, &bytes).unwrap();

        // Sem .sha256: recusa e não toca no alvo.
        assert!(instalar(&novo, &alvo).unwrap_err().contains(".sha256"));
        assert_eq!(std::fs::read(&alvo).unwrap(), exe_falso(1));

        // Hash errado: recusa.
        std::fs::write(lateral(&novo, ".sha256"), sha256_hex(b"x")).unwrap();
        assert!(instalar(&novo, &alvo).is_err());
        assert_eq!(std::fs::read(&alvo).unwrap(), exe_falso(1));

        // Hash certo: troca e guarda o antigo.
        std::fs::write(lateral(&novo, ".sha256"), format!("{}  aero-novo.exe\n", sha256_hex(&bytes))).unwrap();
        let p = instalar(&novo, &alvo).unwrap();
        assert!(!p.assinado);
        assert_eq!(std::fs::read(&alvo).unwrap(), bytes);
        assert_eq!(std::fs::read(dir.join("aero.old.exe")).unwrap(), exe_falso(1));

        // Mesma versão: recusa. Limpeza remove o antigo.
        assert!(instalar(&novo, &alvo).unwrap_err().contains("já é a versão"));
        limpar_antigo(&alvo);
        assert!(!dir.join("aero.old.exe").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
