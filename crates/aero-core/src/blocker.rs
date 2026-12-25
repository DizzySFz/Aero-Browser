//! Motor real de bloqueio (M2) usando `adblock` (adblock-rust) com lista offline embutida.
//!
//! Sem Win32/COM: recebe URL, origem e tipo de recurso e responde se deve bloquear,
//! além de gerar o script cosmético (CSS/scriptlets) por página.

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use std::collections::HashSet;

/// Lista offline compacta embutida no binário (sem download de listas em segundo plano).
const LISTA_OFFLINE: &str = include_str!("adblock-offline.txt");

/// Classes/ids comuns consultados para seletores genéricos da lista embutida.
const GENERICOS_CLASSES: &[&str] = &[
    "ad", "ads", "adsbygoogle", "ad-banner", "ad-container", "ad-slot", "ad-wrapper",
    "ad-placeholder", "advertisement", "advert", "google-ad", "sponsored", "sponsored-content",
    "banner-ad", "popup-ad", "sticky-ad", "interstitial", "native-ad", "promo-ad", "text-ad",
    "sidebar-ad", "video-ad", "adsbox",
];
const GENERICOS_IDS: &[&str] = &[
    "ad", "ads", "ad-banner", "ad-container", "ad-slot", "ad-wrapper", "advertisement",
    "sponsored", "banner-ad", "google_ads_iframe", "adframe", "adsframe", "advert",
];

pub struct AdBlocker {
    engine: Engine,
    regras: usize,
}

impl AdBlocker {
    /// Cria o motor com a lista offline embutida. Não acessa a rede.
    pub fn new_offline() -> Self {
        let mut set = FilterSet::new(false);
        set.add_filter_list(LISTA_OFFLINE.to_string(), ParseOptions::default());
        let regras = LISTA_OFFLINE
            .lines()
            .filter(|l| {
                let t = l.trim();
                !t.is_empty() && !t.starts_with('!') && !t.starts_with('[')
            })
            .count();
        let engine = Engine::new_with_filter_set(set);
        Self { engine, regras }
    }

    pub fn total_regras(&self) -> usize {
        self.regras
    }

    /// Consulta o motor real para um recurso de rede. `tipo` usa nomes do adblock
    /// (`script`, `image`, `xmlhttprequest`, `document`, `subdocument`, ...).
    pub fn deve_bloquear(&self, url: &str, origem: &str, tipo: &str) -> bool {
        if url.is_empty() || url.starts_with("aero://") || url.starts_with("about:") {
            return false;
        }
        let Ok(req) = Request::new(url, origem, tipo, "get") else {
            return false;
        };
        self.engine.check_network_request(&req).should_block()
    }

    /// Gera script cosmético (oculta seletores específicos do site + genéricos conhecidos
    /// e injeta scriptlets) para uma página. Retorna string vazia se nada se aplica.
    pub fn script_cosmetico(&self, page_url: &str) -> String {
        let resources = self.engine.url_cosmetic_resources(page_url);
        let mut seletores: Vec<String> = resources.hide_selectors.iter().cloned().collect();
        if !resources.generichide {
            let exceptions: HashSet<String> = resources.exceptions.clone();
            let genericos = self.engine.hidden_class_id_selectors(
                GENERICOS_CLASSES.iter(),
                GENERICOS_IDS.iter(),
                &exceptions,
            );
            for s in genericos {
                if !seletores.contains(&s) {
                    seletores.push(s);
                }
            }
        }
        let css = if seletores.is_empty() {
            String::new()
        } else {
            let mut css = String::new();
            for s in seletores {
                // Escapa aspas e impede quebra de bloco de estilo.
                let limpo = s.replace(['<', '>', '{', '}', '\\'], "");
                css.push_str(&format!("{limpo} {{ display: none !important; }}\n"));
            }
            css
        };
        if css.is_empty() && resources.injected_script.trim().is_empty() {
            return String::new();
        }
        let css_json = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".into());
        let inj_json = serde_json::to_string(&resources.injected_script)
            .unwrap_or_else(|_| "\"\"".into());
        format!(
            "(function(){{ try {{ var s=document.getElementById('aero-cosmetic'); if(!s){{ s=document.createElement('style'); s.id='aero-cosmetic'; (document.head||document.documentElement).appendChild(s); }} s.textContent={css_json}; }} catch(e){{}} try {{ eval({inj_json}); }} catch(e){{}} }})();"
        )
    }
}

impl Default for AdBlocker {
    fn default() -> Self {
        Self::new_offline()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloqueia_rastreadores_conhecidos_e_libera_site_normal() {
        let b = AdBlocker::new_offline();
        assert!(b.deve_bloquear(
            "https://www.googletagmanager.com/gtm.js?id=GTM-123",
            "https://noticias.exemplo.com.br/",
            "script"
        ));
        assert!(b.deve_bloquear(
            "https://googleads.g.doubleclick.net/pagead/ads",
            "https://noticias.exemplo.com.br/",
            "subdocument"
        ));
        assert!(b.deve_bloquear(
            "https://www.google-analytics.com/analytics.js",
            "https://loja.exemplo.com/",
            "script"
        ));
        assert!(!b.deve_bloquear(
            "https://cdn.exemplo.com/app.js",
            "https://exemplo.com/",
            "script"
        ));
        assert!(!b.deve_bloquear(
            "https://example.com/",
            "https://example.com/",
            "document"
        ));
        assert!(b.total_regras() > 30);
    }

    #[test]
    fn cosmetico_oculta_seletores_da_lista() {
        let b = AdBlocker::new_offline();
        let js = b.script_cosmetico("https://exemplo.com/noticia");
        assert!(js.contains("aero-cosmetic"));
        assert!(js.contains("adsbygoogle") || js.contains(".ads") || js.contains("ad-banner"));
        assert!(!js.contains("body"));
        assert!(!js.contains(".card"));
    }

    #[test]
    fn excecao_documento_evita_bloqueio_de_rede() {
        let b = AdBlocker::new_offline();
        // A lista tem `@@||example.com^$document`; recursoso de terceiros ainda podem ser bloqueados,
        // mas o documento principal do próprio example.com não é bloqueado.
        assert!(!b.deve_bloquear(
            "https://example.com/anuncio",
            "https://example.com/",
            "document"
        ));
    }
}
