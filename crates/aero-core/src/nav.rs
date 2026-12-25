use crate::config::SearchEngine;
use url::Url;

/// Ação decidida ao pressionar Enter na barra de endereços.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressAction {
    Navigate(String),
    Internal(String),
    Search { query: String, url: String },
    ConfirmExternal(String),
    Empty,
}

pub const INTERNAL_ORIGIN_PREFIX: &str = "http://aero.localhost/";

pub fn internal_to_webview_url(aero_url: &str) -> Option<String> {
    let rest = aero_url.strip_prefix("aero://")?;
    let trimmed = rest.trim_start_matches('/');
    if trimmed.is_empty() {
        Some(format!("{INTERNAL_ORIGIN_PREFIX}nova-aba"))
    } else {
        Some(format!("{INTERNAL_ORIGIN_PREFIX}{trimmed}"))
    }
}

pub fn display_url_for_bar(raw_url: &str) -> String {
    if let Some(rest) = raw_url.strip_prefix(INTERNAL_ORIGIN_PREFIX) {
        let clean = rest.trim_end_matches('/');
        return format!("aero://{clean}");
    }
    if let Some(rest) = raw_url.strip_prefix("https://aero.localhost/") {
        let clean = rest.trim_end_matches('/');
        return format!("aero://{clean}");
    }
    if raw_url == "about:blank" {
        return String::new();
    }
    raw_url.to_string()
}

/// Extrai o domínio principal legível (sem `www.`) para exibição centralizada estilo Safari.
pub fn extract_domain(raw_url: &str) -> String {
    if raw_url.is_empty() || raw_url == "aero://nova-aba" || raw_url == "about:blank" {
        return String::new();
    }
    if let Some(rest) = raw_url.strip_prefix("aero://") {
        return format!("aero://{rest}");
    }
    if let Ok(parsed) = Url::parse(raw_url) {
        if let Some(host) = parsed.host_str() {
            return host.strip_prefix("www.").unwrap_or(host).to_string();
        }
    }
    raw_url.to_string()
}

/// Host normalizado (minúsculo, sem `www.`) para persistir zoom/permissões por site.
/// Retorna `None` para páginas internas, `about:blank` e URLs sem host.
pub fn site_host(raw_url: &str) -> Option<String> {
    if raw_url.is_empty() || raw_url.starts_with("aero://") || raw_url == "about:blank" {
        return None;
    }
    let parsed = Url::parse(raw_url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?.to_ascii_lowercase();
    Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
}

pub fn is_external_scheme(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url) else {
        return false;
    };
    !matches!(
        parsed.scheme(),
        "http" | "https" | "aero" | "about" | "blob" | "data" | "file"
    )
}

pub fn classify_address_input(input: &str, search_engine: &SearchEngine) -> AddressAction {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return AddressAction::Empty;
    }

    if trimmed.starts_with("aero://") {
        return AddressAction::Internal(trimmed.to_string());
    }

    if trimmed == "about:blank" {
        return AddressAction::Navigate(trimmed.to_string());
    }

    if let Ok(parsed) = Url::parse(trimmed) {
        let scheme = parsed.scheme();
        if scheme == "http" || scheme == "https" || scheme == "file" {
            return AddressAction::Navigate(parsed.to_string());
        }
        if !trimmed.contains(' ')
            && scheme.eq_ignore_ascii_case("localhost")
            && trimmed
                .split_once(':')
                .is_some_and(|(_, port)| port.chars().next().is_some_and(|c| c.is_ascii_digit()))
        {
            return AddressAction::Navigate(format!("http://{trimmed}"));
        }
        if is_external_scheme(trimmed) {
            return AddressAction::ConfirmExternal(trimmed.to_string());
        }
    }

    let no_spaces = !trimmed.contains(char::is_whitespace);
    let host_part = trimmed.split('/').next().unwrap_or(trimmed);
    let host_only = host_part.split(':').next().unwrap_or(host_part);

    let looks_like_localhost = host_only.eq_ignore_ascii_case("localhost");
    let looks_like_ipv4 = host_only.split('.').count() == 4
        && host_only.split('.').all(|seg| seg.parse::<u8>().is_ok());
    let looks_like_domain = host_only.contains('.')
        && !host_only.starts_with('.')
        && !host_only.ends_with('.')
        && host_only
            .rsplit('.')
            .next()
            .is_some_and(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()));

    if no_spaces && (looks_like_localhost || looks_like_ipv4 || looks_like_domain) {
        let scheme = if looks_like_localhost || looks_like_ipv4 {
            "http"
        } else {
            "https"
        };
        let candidate = format!("{scheme}://{trimmed}");
        if let Ok(parsed) = Url::parse(&candidate) {
            return AddressAction::Navigate(parsed.to_string());
        }
    }

    AddressAction::Search {
        query: trimmed.to_string(),
        url: search_engine.build_query_url(trimmed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifica_urls_dominios_internos_e_buscas() {
        let se = SearchEngine::default();
        assert_eq!(classify_address_input("   ", &se), AddressAction::Empty);
        assert_eq!(
            classify_address_input("aero://nova-aba", &se),
            AddressAction::Internal("aero://nova-aba".into())
        );
        assert_eq!(
            classify_address_input("example.com", &se),
            AddressAction::Navigate("https://example.com/".into())
        );
        assert_eq!(
            classify_address_input("localhost:8080/teste", &se),
            AddressAction::Navigate("http://localhost:8080/teste".into())
        );
        assert_eq!(
            classify_address_input("127.0.0.1:3000", &se),
            AddressAction::Navigate("http://127.0.0.1:3000/".into())
        );
        assert_eq!(
            classify_address_input("mailto:teste@exemplo.com", &se),
            AddressAction::ConfirmExternal("mailto:teste@exemplo.com".into())
        );
        match classify_address_input("clima curitiba", &se) {
            AddressAction::Search { query, url } => {
                assert_eq!(query, "clima curitiba");
                assert!(url.contains("clima+curitiba"));
            }
            other => panic!("esperava Search, veio {other:?}"),
        }
    }

    #[test]
    fn converte_urls_internas_e_extrai_dominio() {
        assert_eq!(
            internal_to_webview_url("aero://nova-aba").as_deref(),
            Some("http://aero.localhost/nova-aba")
        );
        assert_eq!(
            display_url_for_bar("http://aero.localhost/nova-aba"),
            "aero://nova-aba"
        );
        assert_eq!(extract_domain("https://www.github.com/rust-lang"), "github.com");
        assert_eq!(extract_domain("aero://nova-aba"), "");
        assert_eq!(site_host("https://www.Exemplo.com/a").as_deref(), Some("exemplo.com"));
        assert_eq!(site_host("aero://nova-aba"), None);
        assert_eq!(site_host("about:blank"), None);
    }
}
