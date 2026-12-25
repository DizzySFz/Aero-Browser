//! Implementação Windows do navegador Aero (janela DWM arredondada, casca Safari/Sequoia e WebView2 do sistema).

#[cfg(target_os = "windows")]
mod dwm_frame;
#[cfg(target_os = "windows")]
mod theme;
#[cfg(target_os = "windows")]
pub mod update_apply;
#[cfg(target_os = "windows")]
pub mod update_github;
#[cfg(target_os = "windows")]
mod vault;
#[cfg(target_os = "windows")]
mod win_app;

#[cfg(target_os = "windows")]
pub use win_app::WindowsPlatform;

#[cfg(not(target_os = "windows"))]
compile_error!("aero-win deve ser compilado apenas no Windows.");
