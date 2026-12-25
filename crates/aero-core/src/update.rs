//! Atualizações do Aero (regras puras, sem rede nem Win32).
//!
//! 1. **Pelo GitHub Releases** (fonte oficial `DizzySFz/Aero-Browser`): a camada Windows
//!    busca [`URL_ATUALIZACAO_ONLINE`], esta camada confere se a resposta é do repositório
//!    oficial, compara versões e acha o hash do instalador no `SHA256SUMS.txt` da mesma
//!    release. Nada é baixado nem instalado sem clique do usuário.
//! 2. **A partir de arquivo** (M5): o usuário escolhe um `aero.exe` com `<arquivo>.sha256`
//!    ao lado. Quando houver chave pública Ed25519 embutida, também exige `.sig`.

use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};

/// Repositório oficial (decisão de João, 2026-12-24).
pub const REPOSITORIO_OFICIAL: &str = "DizzySFz/Aero-Browser";
/// Página pública de releases.
pub const PAGINA_RELEASES: &str = "https://github.com/DizzySFz/Aero-Browser/releases";
/// API pública do GitHub para a release mais recente (sem conta e sem token).
pub const URL_ATUALIZACAO_ONLINE: &str =
    "https://api.github.com/repos/DizzySFz/Aero-Browser/releases/latest";
/// Prefixo obrigatório dos arquivos baixados: só releases do repositório oficial.
pub const PREFIXO_DOWNLOAD_OFICIAL: &str =
    "https://github.com/DizzySFz/Aero-Browser/releases/download/";
/// Nomes exatos dos arquivos publicados em cada release.
pub const ARQUIVO_INSTALADOR: &str = "Aero-Setup-x64.exe";
pub const ARQUIVO_PORTATIL: &str = "Aero-Portable-x64.zip";
pub const ARQUIVO_SOMAS: &str = "SHA256SUMS.txt";
/// Limite do instalador baixado (o atual tem ~4 MB).
pub const TAMANHO_MAX_INSTALADOR: u64 = 200 * 1024 * 1024;

/// Versão semântica `MAIOR.MENOR.CORRECAO[-pre]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versao {
    pub maior: u64,
    pub menor: u64,
    pub correcao: u64,
    pub pre: Option<String>,
}

impl Versao {
    pub fn ler(texto: &str) -> Option<Versao> {
        let t = texto.trim();
        let t = t.strip_prefix('v').or_else(|| t.strip_prefix('V')).unwrap_or(t);
        let t = t.split('+').next()?;
        let (nums, pre) = match t.split_once('-') {
            Some((n, p)) if !p.is_empty() => (n, Some(p.to_string())),
            Some(_) => return None,
            None => (t, None),
        };
        let mut it = nums.split('.');
        let num = |s: Option<&str>| -> Option<u64> {
            let s = s?;
            if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            s.parse().ok()
        };
        let v = Versao { maior: num(it.next())?, menor: num(it.next())?, correcao: num(it.next())?, pre };
        if it.next().is_some() {
            return None;
        }
        Some(v)
    }
}

impl std::fmt::Display for Versao {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.maior, self.menor, self.correcao)?;
        if let Some(p) = &self.pre {
            write!(f, "-{p}")?;
        }
        Ok(())
    }
}

impl PartialOrd for Versao {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Versao {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.maior, self.menor, self.correcao)
            .cmp(&(other.maior, other.menor, other.correcao))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => std::cmp::Ordering::Equal,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (Some(_), None) => std::cmp::Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

/// Um arquivo anexado à release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArquivoRelease {
    pub nome: String,
    pub url: String,
    pub tamanho: u64,
}

/// Release oficial já conferida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseOficial {
    pub tag: String,
    pub versao: Versao,
    pub pagina: String,
    pub notas: String,
    pub instalador: ArquivoRelease,
    pub portatil: Option<ArquivoRelease>,
    pub somas: ArquivoRelease,
}

/// Resultado da comparação com a versão em uso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verificacao {
    Atualizado { atual: Versao, publicada: Versao },
    NovaVersao(ReleaseOficial),
}

/// Confere a resposta de `releases/latest` e devolve só o que interessa.
/// Recusa rascunho, pré-lançamento, release de outro repositório e release sem os arquivos.
pub fn analisar_release(json: &str) -> Result<ReleaseOficial, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|_| "Resposta do GitHub em formato inesperado.".to_string())?;
    if v.get("draft").and_then(|d| d.as_bool()).unwrap_or(false)
        || v.get("prerelease").and_then(|d| d.as_bool()).unwrap_or(false)
    {
        return Err("A release mais recente é rascunho ou pré-lançamento; nada a instalar.".into());
    }
    let tag = v.get("tag_name").and_then(|t| t.as_str()).unwrap_or_default().to_string();
    let versao = Versao::ler(&tag).ok_or_else(|| format!("Tag de versão inválida na release: \"{tag}\"."))?;
    let pagina = v.get("html_url").and_then(|t| t.as_str()).unwrap_or_default().to_string();
    if !pagina.starts_with(&format!("{PAGINA_RELEASES}/")) {
        return Err("A release não pertence ao repositório oficial do Aero.".into());
    }
    let notas = v.get("body").and_then(|t| t.as_str()).unwrap_or_default().to_string();
    let achar = |nome: &str| -> Result<Option<ArquivoRelease>, String> {
        let Some(lista) = v.get("assets").and_then(|a| a.as_array()) else {
            return Ok(None);
        };
        for a in lista {
            if a.get("name").and_then(|n| n.as_str()) == Some(nome) {
                let url = a.get("browser_download_url").and_then(|u| u.as_str()).unwrap_or_default();
                if !url.starts_with(&format!("{PREFIXO_DOWNLOAD_OFICIAL}{tag}/")) {
                    return Err(format!("O arquivo {nome} não vem da release oficial do Aero."));
                }
                let tamanho = a.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
                return Ok(Some(ArquivoRelease { nome: nome.to_string(), url: url.to_string(), tamanho }));
            }
        }
        Ok(None)
    };
    let instalador = achar(ARQUIVO_INSTALADOR)?
        .ok_or_else(|| format!("A release {tag} não tem o arquivo {ARQUIVO_INSTALADOR}."))?;
    let somas = achar(ARQUIVO_SOMAS)?.ok_or_else(|| format!("A release {tag} não tem o arquivo {ARQUIVO_SOMAS}."))?;
    let portatil = achar(ARQUIVO_PORTATIL)?;
    if instalador.tamanho == 0 || instalador.tamanho > TAMANHO_MAX_INSTALADOR {
        return Err("Tamanho do instalador da release fora do esperado.".into());
    }
    Ok(ReleaseOficial { tag, versao, pagina, notas, instalador, portatil, somas })
}

/// Compara a versão em uso com a release oficial.
pub fn verificar(atual: &str, json_release: &str) -> Result<Verificacao, String> {
    let atual = Versao::ler(atual).ok_or("Versão atual do Aero inválida.")?;
    let rel = analisar_release(json_release)?;
    if rel.versao > atual {
        Ok(Verificacao::NovaVersao(rel))
    } else {
        Ok(Verificacao::Atualizado { atual, publicada: rel.versao })
    }
}

/// Hash (maiúsculo) de `nome` dentro de um `SHA256SUMS.txt` no formato `hash  nome`.
pub fn hash_em_somas(texto: &str, nome: &str) -> Option<String> {
    texto.lines().find_map(|linha| {
        let linha = linha.trim().trim_start_matches('\u{feff}');
        let (hash, resto) = linha.split_once(char::is_whitespace)?;
        let arq = resto.trim().trim_start_matches('*');
        if arq == nome && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            Some(hash.to_ascii_uppercase())
        } else {
            None
        }
    })
}

/// Confere o instalador baixado contra o `SHA256SUMS.txt` e o tamanho anunciado.
pub fn conferir_instalador(bytes: &[u8], somas: &str, esperado: &ArquivoRelease) -> Result<String, String> {
    if bytes.len() as u64 != esperado.tamanho {
        return Err("O download veio incompleto ou com tamanho diferente do anunciado. Nada foi instalado.".into());
    }
    if !bytes.starts_with(b"MZ") {
        return Err("O arquivo baixado não é um instalador do Windows. Nada foi instalado.".into());
    }
    let Some(hash_publicado) = hash_em_somas(somas, &esperado.nome) else {
        return Err(format!("O {ARQUIVO_SOMAS} da release não lista {}. Nada foi instalado.", esperado.nome));
    };
    let real = sha256_hex(bytes);
    if real != hash_publicado {
        return Err("O SHA-256 do instalador não confere com o publicado na release. O download foi apagado e nada foi instalado.".into());
    }
    Ok(real)
}

/// Resumo curto das notas (sem Markdown pesado) para o modal.
pub fn resumir_notas(md: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for linha in md.lines() {
        let l = linha.trim().trim_start_matches('#').trim();
        if l.is_empty() || l.starts_with("```") || l.starts_with('|') {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(l);
        if out.chars().count() >= max_chars {
            break;
        }
    }
    if out.chars().count() > max_chars {
        let mut t: String = out.chars().take(max_chars.saturating_sub(1)).collect();
        t.push('…');
        t
    } else {
        out
    }
}

/// Chave pública Ed25519 de quem publica o Aero. `None` até João decidir a chave;
/// enquanto for `None`, só o SHA-256 é conferido e a UI diz isso claramente.
pub const CHAVE_PUBLICA_ATUALIZACAO: Option<[u8; 32]> = None;

/// Limites de tamanho aceitos para um executável do Aero.
pub const TAMANHO_MIN: usize = 512 * 1024;
pub const TAMANHO_MAX: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacoteVerificado {
    pub sha256_hex: String,
    pub tamanho: usize,
    /// `true` só quando a assinatura Ed25519 foi conferida com a chave embutida.
    pub assinado: bool,
}

/// SHA-256 em hexadecimal maiúsculo (mesmo formato do `Get-FileHash` do Windows).
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02X}")).collect()
}

/// Lê o hash de um arquivo `.sha256`. Aceita só o hash, o formato `sha256sum`
/// (`hash  nome`) ou a saída de `Get-FileHash` com a linha do hash.
pub fn ler_hash_arquivo(texto: &str) -> Option<String> {
    let texto = texto.trim_start_matches('\u{feff}');
    texto
        .split(|c: char| c.is_whitespace() || c == '*')
        .map(|t| t.trim())
        .find(|t| t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|t| t.to_ascii_uppercase())
}

/// Lê uma assinatura Ed25519 em 64 bytes crus ou 128 caracteres hexadecimais.
pub fn ler_assinatura(bytes: &[u8]) -> Option<[u8; 64]> {
    if bytes.len() == 64 {
        let mut out = [0u8; 64];
        out.copy_from_slice(bytes);
        return Some(out);
    }
    let txt = std::str::from_utf8(bytes).ok()?.trim();
    if txt.len() != 128 {
        return None;
    }
    let mut out = [0u8; 64];
    for (i, chunk) in txt.as_bytes().chunks(2).enumerate() {
        let s = std::str::from_utf8(chunk).ok()?;
        out[i] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(out)
}

/// Confere um pacote de atualização. Retorna mensagem de erro em pt-BR se recusar.
pub fn verificar_pacote(
    exe: &[u8],
    hash_texto: Option<&str>,
    assinatura: Option<&[u8]>,
    chave_publica: Option<&[u8; 32]>,
) -> Result<PacoteVerificado, String> {
    if exe.len() < TAMANHO_MIN || exe.len() > TAMANHO_MAX {
        return Err("O arquivo não tem o tamanho de um executável do Aero.".into());
    }
    if !exe.starts_with(b"MZ") {
        return Err("O arquivo escolhido não é um executável do Windows.".into());
    }
    let Some(hash_texto) = hash_texto else {
        return Err("Falta o arquivo .sha256 ao lado do executável. Sem ele o Aero não instala.".into());
    };
    let Some(esperado) = ler_hash_arquivo(hash_texto) else {
        return Err("O arquivo .sha256 não contém um hash SHA-256 válido.".into());
    };
    let real = sha256_hex(exe);
    if real != esperado {
        return Err("O hash SHA-256 não confere: o arquivo pode estar corrompido ou adulterado.".into());
    }
    let assinado = match chave_publica {
        Some(chave) => {
            let Some(sig_bytes) = assinatura else {
                return Err("Falta a assinatura (.sig) exigida por este Aero.".into());
            };
            let Some(sig) = ler_assinatura(sig_bytes) else {
                return Err("A assinatura (.sig) está em formato inválido.".into());
            };
            let vk = VerifyingKey::from_bytes(chave)
                .map_err(|_| "A chave pública embutida é inválida.".to_string())?;
            vk.verify_strict(exe, &Signature::from_bytes(&sig))
                .map_err(|_| "A assinatura Ed25519 não confere. Atualização recusada.".to_string())?;
            true
        }
        None => false,
    };
    Ok(PacoteVerificado {
        sha256_hex: real,
        tamanho: exe.len(),
        assinado,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn exe_falso(n: usize) -> Vec<u8> {
        let mut v = vec![0x41u8; n];
        v[0] = b'M';
        v[1] = b'Z';
        v
    }

    #[test]
    fn hash_confere_e_formatos_aceitos() {
        let exe = exe_falso(TAMANHO_MIN + 10);
        let h = sha256_hex(&exe);
        assert_eq!(h.len(), 64);
        assert_eq!(ler_hash_arquivo(&h.to_ascii_lowercase()), Some(h.clone()));
        assert_eq!(ler_hash_arquivo(&format!("{h}  aero-M5.exe\n")), Some(h.clone()));
        assert_eq!(ler_hash_arquivo(&format!("\u{feff}SHA256 {h} C:\\x\\aero.exe")), Some(h.clone()));
        assert_eq!(ler_hash_arquivo("nada aqui"), None);
        let ok = verificar_pacote(&exe, Some(&h), None, None).unwrap();
        assert!(!ok.assinado);
        assert_eq!(ok.tamanho, exe.len());
    }

    #[test]
    fn recusa_hash_errado_ausente_ou_arquivo_invalido() {
        let exe = exe_falso(TAMANHO_MIN + 10);
        let outro = sha256_hex(b"outra coisa");
        assert!(verificar_pacote(&exe, Some(&outro), None, None).unwrap_err().contains("não confere"));
        assert!(verificar_pacote(&exe, None, None, None).unwrap_err().contains(".sha256"));
        let mut nao_exe = exe.clone();
        nao_exe[0] = b'X';
        let h = sha256_hex(&nao_exe);
        assert!(verificar_pacote(&nao_exe, Some(&h), None, None).is_err());
        let pequeno = exe_falso(100);
        let h = sha256_hex(&pequeno);
        assert!(verificar_pacote(&pequeno, Some(&h), None, None).is_err());
    }

    #[test]
    fn assinatura_ed25519_obrigatoria_quando_ha_chave() {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let exe = exe_falso(TAMANHO_MIN + 10);
        let h = sha256_hex(&exe);
        let sig = sk.sign(&exe).to_bytes();
        let ok = verificar_pacote(&exe, Some(&h), Some(&sig), Some(&pk)).unwrap();
        assert!(ok.assinado);
        let sig_hex: String = sig.iter().map(|b| format!("{b:02x}")).collect();
        assert!(verificar_pacote(&exe, Some(&h), Some(sig_hex.as_bytes()), Some(&pk)).unwrap().assinado);
        assert!(verificar_pacote(&exe, Some(&h), None, Some(&pk)).unwrap_err().contains(".sig"));
        let outra = SigningKey::from_bytes(&[9u8; 32]).sign(&exe).to_bytes();
        assert!(verificar_pacote(&exe, Some(&h), Some(&outra), Some(&pk)).unwrap_err().contains("não confere"));
    }

    fn release_json(tag: &str, repo: &str, com_instalador: bool) -> String {
        let base = format!("https://github.com/{repo}/releases/download/{tag}");
        let mut assets = vec![
            format!(r#"{{"name":"SHA256SUMS.txt","size":200,"browser_download_url":"{base}/SHA256SUMS.txt"}}"#),
            format!(r#"{{"name":"Aero-Portable-x64.zip","size":3000000,"browser_download_url":"{base}/Aero-Portable-x64.zip"}}"#),
        ];
        if com_instalador {
            assets.push(format!(r#"{{"name":"Aero-Setup-x64.exe","size":4000000,"browser_download_url":"{base}/Aero-Setup-x64.exe"}}"#));
        }
        format!(
            r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"html_url":"https://github.com/{repo}/releases/tag/{tag}","body":"Novidades\n- Atualização pelo GitHub","assets":[{}]}}"#,
            assets.join(",")
        )
    }

    #[test]
    fn compara_versoes_semanticas() {
        let v = |s: &str| Versao::ler(s).unwrap();
        assert!(v("v0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("1.0.0-beta.1"));
        assert!(v("0.2.1") > v("0.2.0"));
        assert_eq!(v("v0.2.0"), v("0.2.0"));
        assert_eq!(v("0.2.0").to_string(), "0.2.0");
        assert!(Versao::ler("0.2").is_none());
        assert!(Versao::ler("0.2.x").is_none());
        assert!(Versao::ler("latest").is_none());
    }

    #[test]
    fn analisa_release_do_github() {
        let j = release_json("v0.3.0", "DizzySFz/Aero-Browser", true);
        match verificar("0.2.0", &j).unwrap() {
            Verificacao::NovaVersao(r) => {
                assert_eq!(r.versao.to_string(), "0.3.0");
                assert_eq!(r.instalador.tamanho, 4_000_000);
                assert!(r.portatil.is_some());
                assert!(resumir_notas(&r.notas, 100).contains("Novidades"));
            }
            outro => panic!("esperava nova versão: {outro:?}"),
        }
        assert!(matches!(verificar("0.3.0", &j).unwrap(), Verificacao::Atualizado { .. }));
        assert!(matches!(verificar("0.4.0", &j).unwrap(), Verificacao::Atualizado { .. }));
        // Release sem instalador, de outro repositório, rascunho ou JSON quebrado: recusa.
        assert!(analisar_release(&release_json("v0.3.0", "DizzySFz/Aero-Browser", false)).unwrap_err().contains("Aero-Setup-x64.exe"));
        assert!(analisar_release(&release_json("v0.3.0", "outro/Aero-Browser", true)).is_err());
        assert!(analisar_release(&j.replace("\"draft\":false", "\"draft\":true")).is_err());
        assert!(analisar_release("<html>").is_err());
        // Arquivo apontando para outro lugar dentro de uma release oficial: recusa.
        let desviado = j.replace("releases/download/v0.3.0/Aero-Setup-x64.exe", "releases/download/v0.1.0/Aero-Setup-x64.exe");
        assert!(analisar_release(&desviado).is_err());
    }

    #[test]
    fn confere_instalador_contra_sha256sums() {
        let mut bytes = vec![7u8; 1000];
        bytes[0] = b'M';
        bytes[1] = b'Z';
        let h = sha256_hex(&bytes);
        let somas = format!("{}  Aero-Portable-x64.zip\n{}  Aero-Setup-x64.exe\n", "A".repeat(64), h.to_ascii_lowercase());
        let arq = ArquivoRelease { nome: "Aero-Setup-x64.exe".into(), url: String::new(), tamanho: 1000 };
        assert_eq!(conferir_instalador(&bytes, &somas, &arq).unwrap(), h);
        let mut adulterado = bytes.clone();
        adulterado[500] = 8;
        assert!(conferir_instalador(&adulterado, &somas, &arq).unwrap_err().contains("não confere"));
        assert!(conferir_instalador(&bytes[..999], &somas, &arq).unwrap_err().contains("incompleto"));
        assert!(conferir_instalador(&bytes, "nada", &arq).is_err());
        assert_eq!(hash_em_somas(&somas, "Aero-Portable-x64.zip"), Some("A".repeat(64)));
    }
}
