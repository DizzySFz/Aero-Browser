//! Fronteira de plataforma e motor de renderização do Aero.

use aero_core::{ProfilePaths, ThemeMode};
use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineKind {
    WebView2,
    #[cfg(target_os = "linux")]
    WebKitGtk,
    #[cfg(feature = "servo-experimental")]
    ServoExperimental,
}

impl EngineKind {
    pub fn display_name(self) -> &'static str {
        match self {
            EngineKind::WebView2 => "Microsoft Edge WebView2 (sistema)",
            #[cfg(target_os = "linux")]
            EngineKind::WebKitGtk => "WebKitGTK (sistema)",
            #[cfg(feature = "servo-experimental")]
            EngineKind::ServoExperimental => "Servo (experimental)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LaunchOptions {
    pub initial_url: String,
    pub profile: ProfilePaths,
    pub private_mode: bool,
    pub force_theme: Option<ThemeMode>,
    /// Estado visual inicial opcional (usado para abrir direto numa tela ou capturar prints de revisão).
    pub initial_view: Option<String>,
    /// Arquivo opcional para registrar o tempo (ms) até a primeira tela utilizável em benchmark local.
    pub bench_ready_file: Option<PathBuf>,
    /// Se definido, fecha automaticamente após `N` ms do pronto.
    pub auto_close_after_ms: Option<u64>,
    /// URLs extras para abrir como abas iniciais (útil para testes e prints de múltiplas abas).
    pub extra_urls: Vec<String>,
    /// Abre uma janela nova sem restaurar a sessão anterior (usado por Nova janela).
    pub skip_restore: bool,
    /// Carrega também as abas extras em segundo plano (benchmark de 10 abas carregadas).
    pub eager_tabs: bool,
    /// Limite de inatividade em segundos para suspensão (apenas benchmark local; `None` usa config).
    pub bench_suspend_after_secs: Option<u64>,
    /// Força suspensão desligada neste processo (apenas comparação de benchmark local).
    pub bench_no_suspend: bool,
    /// Não consultar o GitHub ao abrir (benchmarks e testes automatizados).
    pub skip_update_check: bool,
}

pub trait BrowserPlatform {
    fn engine_kind(&self) -> EngineKind;
    fn run(self, options: LaunchOptions) -> Result<()>;
}
