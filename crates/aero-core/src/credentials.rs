//! Regras multiplataforma do cofre de senhas: payload, domínio exato e preenchimento.
//! A criptografia DPAPI e a confirmação do Windows Hello ficam em `aero-win`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultPayload {
    pub usuario: String,
    pub senha: String,
}

impl VaultPayload {
    pub fn new(usuario: &str, senha: &str) -> Self {
        Self {
            usuario: usuario.to_string(),
            senha: senha.to_string(),
        }
    }

    pub fn to_json_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}

/// Normaliza um host: minúsculas, sem espaços, sem ponto final e sem `www.`.
pub fn normalize_host(host: &str) -> String {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    h.strip_prefix("www.").unwrap_or(&h).to_string()
}

/// O preenchimento só acontece quando o domínio do site é exatamente o salvo
/// (sem curinga para subdomínios, sem sufixo parcial).
pub fn exact_domain_match(tab_host: &str, saved_domain: &str) -> bool {
    let t = normalize_host(tab_host);
    let s = normalize_host(saved_domain);
    !t.is_empty() && !s.is_empty() && t == s
}

fn js_string(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string())
}

/// Script injetado na aba para preencher usuário/senha somente no domínio exato
/// e somente se os campos estiverem vazios. Nunca inclui HTML interpretável.
pub fn build_autofill_script(domain: &str, usuario: &str, senha: &str) -> String {
    let d = js_string(&normalize_host(domain));
    let u = js_string(usuario);
    let p = js_string(senha);
    format!(
        r#"(function(){{
  var d={d}, u={u}, p={p};
  var host=String(location.hostname||'').trim().replace(/\.$/,'').toLowerCase().replace(/^www\./,'');
  if(!d || host!==d) return;
  var list=Array.prototype.slice.call(document.querySelectorAll('input[type="password"]'));
  var pw=list.filter(function(i){{ return !i.disabled && !i.readOnly; }})[0];
  if(!pw || pw.value) return;
  var form=pw.form || document;
  var inputs=Array.prototype.slice.call(form.querySelectorAll('input'));
  var user=inputs.filter(function(i){{ var t=(i.type||'text').toLowerCase(); return (t==='email'||t==='text'||t==='tel') && !i.disabled && !i.readOnly; }})[0];
  if(user && !user.value){{ user.value=u; try{{ user.dispatchEvent(new Event('input',{{bubbles:true}})); user.dispatchEvent(new Event('change',{{bubbles:true}})); }}catch(e){{}} }}
  pw.value=p; try{{ pw.dispatchEvent(new Event('input',{{bubbles:true}})); pw.dispatchEvent(new Event('change',{{bubbles:true}})); }}catch(e){{}}
}})();"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominio_exato_sem_subdominio_ou_sufixo() {
        assert!(exact_domain_match("Exemplo.com.", "exemplo.com"));
        assert!(exact_domain_match("www.exemplo.com", "exemplo.com"));
        assert!(exact_domain_match("exemplo.com", "WWW.Exemplo.com"));
        assert!(!exact_domain_match("sub.exemplo.com", "exemplo.com"));
        assert!(!exact_domain_match("exemplo.com.br", "exemplo.com"));
        assert!(!exact_domain_match("", "exemplo.com"));
        assert!(!exact_domain_match("exemplo.com", ""));
    }

    #[test]
    fn payload_serializa_e_volta() {
        let p = VaultPayload::new("joao@exemplo.com", "senha com \"aspas\" e ç");
        let bytes = p.to_json_bytes();
        assert_eq!(VaultPayload::from_json_bytes(&bytes), Some(p));
        assert!(VaultPayload::from_json_bytes(b"nao-e-json").is_none());
    }

    #[test]
    fn script_confere_dominio_exato_e_escapa_senha() {
        let script = build_autofill_script("Exemplo.com", "usuario", "a\"</script>\\b");
        assert!(script.contains("host!==d"));
        assert!(script.contains("\"exemplo.com\""));
        assert!(script.contains("replace(/^www\\./,'')"));
        assert!(script.contains("a\\\"</script>\\\\b"));
        assert!(!script.contains("var d=\"sub.exemplo.com\""));
    }
}
