//! Atualização pelo GitHub Releases: rede via WinHTTP do próprio Windows (sem crate de rede).
//!
//! O que é enviado: uma requisição HTTPS GET comum para `api.github.com` (e, depois do clique
//! do usuário, para o download da release), com o cabeçalho `User-Agent: Aero/<versão>` que a
//! API do GitHub exige. Nenhum token, conta, identificador, histórico ou telemetria.
//! Só roda quando o usuário clica em "Verificar atualizações" ou, se a opção estiver ligada,
//! uma vez alguns segundos depois de abrir o Aero. Nada fica rodando com o Aero fechado.

use aero_core::update::{
    conferir_instalador, verificar, ArquivoRelease, Verificacao, ARQUIVO_INSTALADOR, URL_ATUALIZACAO_ONLINE,
};
use std::path::PathBuf;
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

pub const VERSAO_ATUAL: &str = env!("CARGO_PKG_VERSION");
const LIMITE_JSON: usize = 2 * 1024 * 1024;
const LIMITE_SOMAS: usize = 64 * 1024;

struct Alca(*mut core::ffi::c_void);
impl Drop for Alca {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

fn erro_rede(etapa: &str) -> String {
    let e = windows::core::Error::from_thread();
    tracing::info!(etapa, codigo = e.code().0, "falha de rede na atualização");
    match e.code().0 as u32 & 0xFFFF {
        12007 => "Sem conexão: não foi possível encontrar o GitHub (verifique a internet).".into(),
        12002 => "O GitHub demorou demais para responder. Tente de novo.".into(),
        12029 | 12030 => "Não foi possível conectar ao GitHub.".into(),
        12175 | 12045 | 12169 => "O certificado do servidor não é válido. Atualização cancelada.".into(),
        _ => format!("Falha de rede ao {etapa} (código {}).", e.code().0 as u32 & 0xFFFF),
    }
}

/// GET HTTPS. Só aceita `https://`, segue redirecionamentos só para HTTPS e devolve erro
/// para qualquer status diferente de 200 ou corpo maior que `limite`.
pub fn http_get(endereco: &str, limite: usize, aceitar: &str) -> Result<Vec<u8>, String> {
    let u = url::Url::parse(endereco).map_err(|_| "Endereço inválido.".to_string())?;
    if u.scheme() != "https" {
        return Err("Só downloads HTTPS são aceitos.".into());
    }
    let host = u.host_str().ok_or("Endereço inválido.")?.to_string();
    let mut caminho = u.path().to_string();
    if let Some(q) = u.query() {
        caminho.push('?');
        caminho.push_str(q);
    }
    unsafe {
        let agente = HSTRING::from(format!("Aero/{VERSAO_ATUAL}"));
        let sessao = Alca(WinHttpOpen(&agente, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0));
        if sessao.0.is_null() {
            return Err(erro_rede("abrir a conexão"));
        }
        let _ = WinHttpSetTimeouts(sessao.0, 15_000, 15_000, 30_000, 60_000);
        let protocolos: u32 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | 0x2000; // TLS 1.2 | TLS 1.3
        let _ = WinHttpSetOption(
            Some(sessao.0),
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            Some(std::slice::from_raw_parts(&protocolos as *const u32 as *const u8, 4)),
        );
        let conexao = Alca(WinHttpConnect(sessao.0, &HSTRING::from(host.as_str()), u.port().unwrap_or(443), 0));
        if conexao.0.is_null() {
            return Err(erro_rede("conectar"));
        }
        let req = Alca(WinHttpOpenRequest(
            conexao.0,
            &HSTRING::from("GET"),
            &HSTRING::from(caminho.as_str()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if req.0.is_null() {
            return Err(erro_rede("preparar a requisição"));
        }
        // Nunca seguir redirecionamento de HTTPS para HTTP (padrão do WinHTTP, fixado aqui).
        let politica: u32 = 1; // WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP
        let _ = WinHttpSetOption(
            Some(req.0),
            WINHTTP_OPTION_REDIRECT_POLICY,
            Some(std::slice::from_raw_parts(&politica as *const u32 as *const u8, 4)),
        );
        let cabecalhos: Vec<u16> = format!("Accept: {aceitar}\r\nX-GitHub-Api-Version: 2022-11-28\r\n")
            .encode_utf16()
            .collect();
        WinHttpSendRequest(req.0, Some(&cabecalhos), None, 0, 0, 0).map_err(|_| erro_rede("enviar a requisição"))?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut()).map_err(|_| erro_rede("receber a resposta"))?;
        let mut status: u32 = 0;
        let mut tam: u32 = 4;
        WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut core::ffi::c_void),
            &mut tam,
            std::ptr::null_mut(),
        )
        .map_err(|_| erro_rede("ler a resposta"))?;
        match status {
            200 => {}
            404 => return Err("Nenhuma release publicada encontrada no repositório oficial.".into()),
            403 | 429 => return Err("O GitHub limitou as consultas deste endereço de internet. Tente mais tarde.".into()),
            s => return Err(format!("O GitHub respondeu com erro {s}.")),
        }
        let mut corpo = Vec::new();
        loop {
            let mut disp: u32 = 0;
            WinHttpQueryDataAvailable(req.0, &mut disp).map_err(|_| erro_rede("baixar"))?;
            if disp == 0 {
                break;
            }
            if corpo.len() + disp as usize > limite {
                return Err("O arquivo é maior que o esperado; download interrompido.".into());
            }
            let ini = corpo.len();
            corpo.resize(ini + disp as usize, 0);
            let mut lidos: u32 = 0;
            WinHttpReadData(req.0, corpo[ini..].as_mut_ptr() as *mut _, disp, &mut lidos).map_err(|_| erro_rede("baixar"))?;
            corpo.truncate(ini + lidos as usize);
            if lidos == 0 {
                break;
            }
        }
        Ok(corpo)
    }
}

/// Consulta a release mais recente do repositório oficial e compara com a versão em uso.
pub fn verificar_agora(versao_atual: &str) -> Result<Verificacao, String> {
    let corpo = http_get(URL_ATUALIZACAO_ONLINE, LIMITE_JSON, "application/vnd.github+json")?;
    let texto = String::from_utf8(corpo).map_err(|_| "Resposta do GitHub em formato inesperado.".to_string())?;
    verificar(versao_atual, &texto)
}

/// Pasta temporária do instalador baixado.
pub fn pasta_download() -> PathBuf {
    std::env::temp_dir().join("AeroAtualizacao")
}

/// Baixa `SHA256SUMS.txt` e o instalador da mesma release, confere tamanho, cabeçalho e SHA-256
/// e só então grava o instalador em disco. Qualquer falha apaga o que foi baixado.
pub fn baixar_instalador(instalador: &ArquivoRelease, somas: &ArquivoRelease) -> Result<PathBuf, String> {
    if instalador.nome != ARQUIVO_INSTALADOR {
        return Err("Arquivo de atualização inesperado.".into());
    }
    let somas_bytes = http_get(&somas.url, LIMITE_SOMAS, "application/octet-stream")?;
    let somas_txt = String::from_utf8_lossy(&somas_bytes).to_string();
    let bytes = http_get(&instalador.url, instalador.tamanho as usize + 1, "application/octet-stream")?;
    let pasta = pasta_download();
    let destino = pasta.join(ARQUIVO_INSTALADOR);
    let _ = std::fs::remove_file(&destino);
    let hash = conferir_instalador(&bytes, &somas_txt, instalador)?;
    std::fs::create_dir_all(&pasta).map_err(|_| "Não foi possível criar a pasta temporária do download.".to_string())?;
    std::fs::write(&destino, &bytes).map_err(|_| "Não foi possível salvar o instalador baixado.".to_string())?;
    // Relê do disco: o arquivo que será executado precisa ter o hash conferido.
    match std::fs::read(&destino) {
        Ok(gravado) if aero_core::update::sha256_hex(&gravado) == hash => Ok(destino),
        _ => {
            let _ = std::fs::remove_file(&destino);
            Err("O instalador gravado em disco não confere com o hash publicado. Nada foi instalado.".into())
        }
    }
}

/// Reconfere o instalador já baixado logo antes de executá-lo.
pub fn reconferir(caminho: &std::path::Path, hash: &str) -> bool {
    std::fs::read(caminho)
        .map(|b| aero_core::update::sha256_hex(&b) == hash)
        .unwrap_or(false)
}

/// Aero portátil = existe `aero-portatil.txt` ao lado do executável.
pub fn eh_portatil() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.join("aero-portatil.txt").exists()))
        .unwrap_or(false)
}
