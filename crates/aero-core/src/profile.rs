use anyhow::{Context, Result};
use directories::ProjectDirs;
use std::path::{Path, PathBuf};

/// Caminhos isolados do perfil do usuário para o Aero.
#[derive(Debug, Clone)]
pub struct ProfilePaths {
    pub root_dir: PathBuf,
    pub webview_data_dir: PathBuf,
    pub config_file: PathBuf,
    pub store_file: PathBuf,
    pub db_file: PathBuf,
    pub session_file: PathBuf,
    pub logs_dir: PathBuf,
}

impl ProfilePaths {
    pub fn default_profile() -> Result<Self> {
        let proj = ProjectDirs::from("", "ProjetoAero", "Aero")
            .context("Não foi possível determinar a pasta de dados do usuário")?;
        Ok(Self::from_root(proj.data_local_dir().join("perfil")))
    }

    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let root_dir = root.into();
        let webview_data_dir = root_dir.join("webview2");
        let config_file = root_dir.join("config.json");
        let store_file = root_dir.join("dados.json");
        let db_file = root_dir.join("aero.db");
        let session_file = root_dir.join("sessao.json");
        let logs_dir = root_dir.join("logs");
        Self {
            root_dir,
            webview_data_dir,
            config_file,
            store_file,
            db_file,
            session_file,
            logs_dir,
        }
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        std::fs::create_dir_all(&self.root_dir)
            .with_context(|| format!("Falha ao criar pasta {}", self.root_dir.display()))?;
        std::fs::create_dir_all(&self.webview_data_dir).with_context(|| {
            format!(
                "Falha ao criar pasta de dados do WebView2 {}",
                self.webview_data_dir.display()
            )
        })?;
        std::fs::create_dir_all(&self.logs_dir)
            .with_context(|| format!("Falha ao criar pasta de logs {}", self.logs_dir.display()))?;
        Ok(())
    }

    pub fn root(&self) -> &Path {
        &self.root_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminhos_isolados_a_partir_de_raiz() {
        let p = ProfilePaths::from_root("C:/temp/aero-teste");
        assert!(p.webview_data_dir.ends_with("webview2"));
        assert!(p.config_file.ends_with("config.json"));
        assert!(p.store_file.ends_with("dados.json"));
        assert!(p.db_file.ends_with("aero.db"));
        assert!(p.session_file.ends_with("sessao.json"));
        assert!(p.logs_dir.ends_with("logs"));
    }
}
