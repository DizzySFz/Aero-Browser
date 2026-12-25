use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    #[default]
    Sistema,
    Claro,
    Escuro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum TabLayoutMode {
    /// Estilo Safari Sequoia: abas e endereço integrados na barra superior.
    #[default]
    Compacto,
    /// Estilo clássico do Safari: barra de abas abaixo da barra de ferramentas.
    Separado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchEngine {
    pub nome: String,
    pub modelo_url: String,
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self {
            nome: "DuckDuckGo".to_string(),
            modelo_url: "https://duckduckgo.com/?q=%s".to_string(),
        }
    }
}

impl SearchEngine {
    pub fn presets() -> Vec<SearchEngine> {
        vec![
            SearchEngine {
                nome: "DuckDuckGo".to_string(),
                modelo_url: "https://duckduckgo.com/?q=%s".to_string(),
            },
            SearchEngine {
                nome: "Google".to_string(),
                modelo_url: "https://www.google.com/search?q=%s".to_string(),
            },
            SearchEngine {
                nome: "Brave Search".to_string(),
                modelo_url: "https://search.brave.com/search?q=%s".to_string(),
            },
            SearchEngine {
                nome: "Bing".to_string(),
                modelo_url: "https://www.bing.com/search?q=%s".to_string(),
            },
        ]
    }

    pub fn build_query_url(&self, query: &str) -> String {
        let encoded = url::form_urlencoded::byte_serialize(query.as_bytes()).collect::<String>();
        self.modelo_url.replace("%s", &encoded)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StartPageSections {
    pub favoritos: bool,
    pub visitados_frequencia: bool,
    pub lista_leitura: bool,
    pub relatorio_privacidade: bool,
    pub abas_recentes: bool,
}

impl Default for StartPageSections {
    fn default() -> Self {
        Self {
            favoritos: true,
            visitados_frequencia: true,
            lista_leitura: true,
            relatorio_privacidade: true,
            abas_recentes: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AeroConfig {
    pub versao_esquema: u32,
    pub pagina_inicial: String,
    pub abrir_ao_iniciar: String, // "nova-aba" | "pagina-inicial" | "sessao-anterior"
    pub nova_aba_abre: String,    // "nova-aba" | "vazia" | "pagina-inicial"
    pub pasta_downloads: String,
    pub perguntar_onde_salvar: bool,
    pub limpar_downloads_ao_fechar: bool,
    pub motor_busca: SearchEngine,
    pub sugestoes_locais: bool,
    pub tema: ThemeMode,
    pub layout_abas: TabLayoutMode,
    pub suspensao_minutos: u32,
    pub suspensao_ativa: bool,
    pub suspender_fixadas: bool,
    pub excecoes_suspensao: Vec<String>,
    pub bloqueio_ativo: bool,
    pub excecoes_bloqueio: Vec<String>,
    pub bloquear_cookies_terceiros: bool,
    pub avisar_protocolo_externo: bool,
    pub mostrar_endereco_completo: bool,
    pub zoom_padrao_pct: u32,
    pub escala_fonte_pct: u32,
    pub movimento_reduzido: bool,
    pub efeito_translucido: bool,
    pub log_local_ativo: bool,
    pub papel_parede_nova_aba: String, // "aero-brisa" | "aero-noite" | "aero-neblina" | "nenhum" | "data:..."
    pub secoes_nova_aba: StartPageSections,
    pub salvar_senhas_ativo: bool,
    pub preencher_senhas_auto: bool,
    /// Consultar a release mais recente no GitHub alguns segundos depois de abrir (desligável).
    pub verificar_atualizacoes: bool,
}

impl Default for AeroConfig {
    fn default() -> Self {
        Self {
            versao_esquema: 2,
            pagina_inicial: "aero://nova-aba".to_string(),
            abrir_ao_iniciar: "sessao-anterior".to_string(),
            nova_aba_abre: "nova-aba".to_string(),
            pasta_downloads: String::new(),
            perguntar_onde_salvar: false,
            limpar_downloads_ao_fechar: false,
            motor_busca: SearchEngine::default(),
            sugestoes_locais: true,
            tema: ThemeMode::Sistema,
            layout_abas: TabLayoutMode::Compacto,
            suspensao_minutos: 5,
            suspensao_ativa: true,
            suspender_fixadas: false,
            excecoes_suspensao: Vec::new(),
            bloqueio_ativo: true,
            excecoes_bloqueio: Vec::new(),
            bloquear_cookies_terceiros: true,
            avisar_protocolo_externo: true,
            mostrar_endereco_completo: false,
            zoom_padrao_pct: 100,
            escala_fonte_pct: 100,
            movimento_reduzido: false,
            efeito_translucido: true,
            log_local_ativo: false,
            papel_parede_nova_aba: "aero-brisa".to_string(),
            secoes_nova_aba: StartPageSections::default(),
            salvar_senhas_ativo: false,
            preencher_senhas_auto: false,
            verificar_atualizacoes: true,
        }
    }
}

impl AeroConfig {
    pub fn load(path: &std::path::Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        // Aceita arquivos salvos por editores do Windows que incluem BOM UTF-8.
        let clean = raw.trim_start_matches('\u{feff}');
        serde_json::from_str(clean).unwrap_or_default()
    }

    pub fn save(&self, path: &std::path::Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn is_blocker_enabled_for(&self, domain: &str) -> bool {
        if !self.bloqueio_ativo {
            return false;
        }
        let d = domain.to_ascii_lowercase();
        !self
            .excecoes_bloqueio
            .iter()
            .any(|e| e.eq_ignore_ascii_case(&d))
    }

    pub fn toggle_blocker_for(&mut self, domain: &str) -> bool {
        let d = domain.to_ascii_lowercase();
        if let Some(pos) = self
            .excecoes_bloqueio
            .iter()
            .position(|e| e.eq_ignore_ascii_case(&d))
        {
            self.excecoes_bloqueio.remove(pos);
            true
        } else {
            self.excecoes_bloqueio.push(d);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busca_codifica_espacos_e_acentos() {
        let engine = SearchEngine::default();
        let out = engine.build_query_url("navegador leve café");
        assert!(out.starts_with("https://duckduckgo.com/?q="));
        assert!(out.contains("navegador+leve+caf%C3%A9"));
    }

    #[test]
    fn config_padrao_sem_telemetria_e_com_suspensao() {
        let cfg = AeroConfig::default();
        assert_eq!(cfg.pagina_inicial, "aero://nova-aba");
        assert!(cfg.suspensao_ativa);
        assert!(cfg.bloqueio_ativo);
        assert_eq!(cfg.suspensao_minutos, 5);
        assert!(!cfg.log_local_ativo);
        assert_eq!(cfg.layout_abas, TabLayoutMode::Compacto);
    }

    #[test]
    fn excecao_bloqueio_por_dominio() {
        let mut cfg = AeroConfig::default();
        assert!(cfg.is_blocker_enabled_for("exemplo.com"));
        let enabled = cfg.toggle_blocker_for("Exemplo.com");
        assert!(!enabled);
        assert!(!cfg.is_blocker_enabled_for("exemplo.com"));
        let enabled_again = cfg.toggle_blocker_for("exemplo.com");
        assert!(enabled_again);
        assert!(cfg.is_blocker_enabled_for("exemplo.com"));
    }
}
