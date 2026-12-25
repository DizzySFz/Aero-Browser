#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aero_core::{ProfilePaths, ThemeMode};
use aero_platform::{BrowserPlatform, LaunchOptions};
use anyhow::Result;
use std::path::PathBuf;

/// Se existir `aero-portatil.txt` ao lado do executável, o Aero roda como portátil.
fn portable_profile_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    if dir.join("aero-portatil.txt").exists() {
        Some(dir.join("Perfil"))
    } else {
        None
    }
}

fn main() -> Result<()> {
    let mut initial_url = "aero://nova-aba".to_string();
    let mut custom_profile: Option<PathBuf> = None;
    let mut bench_ready_file: Option<PathBuf> = None;
    let mut auto_close_after_ms: Option<u64> = None;
    let mut private_mode = false;
    let mut force_theme: Option<ThemeMode> = None;
    let mut initial_view: Option<String> = None;
    let mut extra_urls: Vec<String> = Vec::new();
    let mut enable_log = false;
    let mut skip_restore = false;
    let mut eager_tabs = false;
    let mut bench_suspend_after_secs: Option<u64> = None;
    let mut bench_no_suspend = false;
    let mut cleanup_dir: Option<PathBuf> = None;
    let mut apply_update: Option<PathBuf> = None;
    let mut skip_update_check = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--sem-verificar-atualizacao" => skip_update_check = true,
            "--verificar-atualizacao" => {
                // Diagnóstico sem janela: consulta o GitHub e mostra o resultado.
                #[cfg(target_os = "windows")]
                {
                    use aero_core::update::Verificacao;
                    let atual = args.next().unwrap_or_else(|| aero_win::update_github::VERSAO_ATUAL.to_string());
                    match aero_win::update_github::verificar_agora(&atual) {
                        Ok(Verificacao::Atualizado { atual, publicada }) => {
                            println!("Atualizado: em uso {atual}, publicada {publicada}");
                            std::process::exit(0);
                        }
                        Ok(Verificacao::NovaVersao(r)) => {
                            println!("Nova versão {} ({} bytes): {}", r.versao, r.instalador.tamanho, r.instalador.url);
                            if args.next().as_deref() == Some("--baixar") {
                                match aero_win::update_github::baixar_instalador(&r.instalador, &r.somas) {
                                    Ok(c) => println!("Baixado e conferido: {}", c.display()),
                                    Err(e) => {
                                        println!("Download recusado: {e}");
                                        std::process::exit(3);
                                    }
                                }
                            }
                            std::process::exit(10);
                        }
                        Err(e) => {
                            println!("Erro: {e}");
                            std::process::exit(2);
                        }
                    }
                }
            }
            "--aplicar-atualizacao" => {
                if let Some(val) = args.next() {
                    apply_update = Some(PathBuf::from(val));
                }
            }
            "--cleanup-dir" => {
                if let Some(val) = args.next() {
                    cleanup_dir = Some(PathBuf::from(val));
                }
            }
            "--url" => {
                if let Some(val) = args.next() {
                    initial_url = val;
                }
            }
            "--extra-url" => {
                if let Some(val) = args.next() {
                    extra_urls.push(val);
                }
            }
            "--user-data-dir" => {
                if let Some(val) = args.next() {
                    custom_profile = Some(PathBuf::from(val));
                }
            }
            "--private" => {
                private_mode = true;
            }
            "--new-window" => {
                skip_restore = true;
            }
            "--eager-tabs" => {
                eager_tabs = true;
            }
            "--bench-suspend-sec" => {
                if let Some(val) = args.next() {
                    bench_suspend_after_secs = val.parse().ok();
                }
            }
            "--bench-no-suspend" => {
                bench_no_suspend = true;
            }
            "--theme" => {
                if let Some(val) = args.next() {
                    force_theme = match val.as_str() {
                        "claro" | "light" => Some(ThemeMode::Claro),
                        "escuro" | "dark" => Some(ThemeMode::Escuro),
                        _ => Some(ThemeMode::Sistema),
                    };
                }
            }
            "--view" => {
                if let Some(val) = args.next() {
                    initial_view = Some(val);
                }
            }
            "--bench-ready-file" => {
                if let Some(val) = args.next() {
                    bench_ready_file = Some(PathBuf::from(val));
                }
            }
            "--auto-close-ms" => {
                if let Some(val) = args.next() {
                    auto_close_after_ms = val.parse().ok();
                }
            }
            "--log-local" => {
                enable_log = true;
            }
            other if !other.starts_with('-') => {
                initial_url = other.to_string();
            }
            _ => {}
        }
    }

    if enable_log {
        let _ = tracing_subscriber::fmt()
            .with_env_filter("info")
            .try_init();
    }

    // Atualização local verificada sem abrir janela (usada em testes e por quem
    // prefere a linha de comando). Código de saída 0 = instalada, 2 = recusada.
    #[cfg(target_os = "windows")]
    if let Some(pkg) = apply_update {
        let alvo = std::env::current_exe()?;
        return match aero_win::update_apply::instalar(&pkg, &alvo) {
            Ok(p) => {
                println!("Atualização instalada. SHA-256 {} ({} bytes, assinada: {})", p.sha256_hex, p.tamanho, p.assinado);
                Ok(())
            }
            Err(e) => {
                println!("Atualização recusada: {e}");
                std::process::exit(2);
            }
        };
    }
    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe() {
        aero_win::update_apply::limpar_antigo(&exe);
    }

    // Modo auxiliar de limpeza: apaga um perfil temporário privado assim que o
    // processo principal (e os filhos do WebView2) soltarem os arquivos.
    if let Some(dir) = cleanup_dir {
        for _ in 0..160 {
            if std::fs::remove_dir_all(&dir).is_ok() || !dir.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        return Ok(());
    }

    let profile = if private_mode {
        let temp_name = format!(
            "aero-privado-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0)
        );
        ProfilePaths::from_root(std::env::temp_dir().join(temp_name))
    } else {
        match custom_profile {
            Some(dir) => ProfilePaths::from_root(dir),
            None => match portable_profile_dir() {
                // Versão portátil: perfil na pasta "Perfil" ao lado do aero.exe.
                Some(dir) => ProfilePaths::from_root(dir),
                None => ProfilePaths::default_profile()?,
            },
        }
    };

    // Pânico vira um arquivo de texto local (só se o log local estiver ligado: --log-local
    // ou Configurações › Avançado). Nada sai do computador.
    if !private_mode
        && (enable_log || aero_core::AeroConfig::load(&profile.config_file).log_local_ativo)
    {
        let destino = profile.logs_dir.join("ultimo-erro.txt");
        let anterior = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = std::fs::create_dir_all(destino.parent().unwrap_or(std::path::Path::new(".")));
            let quando = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = std::fs::write(
                &destino,
                format!("Aero {} — erro interno (unix {quando}):\n{info}\n", env!("CARGO_PKG_VERSION")),
            );
            anterior(info);
        }));
    }

    let options = LaunchOptions {
        initial_url,
        profile: profile.clone(),
        private_mode,
        force_theme,
        initial_view,
        bench_ready_file,
        auto_close_after_ms,
        extra_urls,
        skip_restore,
        eager_tabs,
        bench_suspend_after_secs,
        bench_no_suspend,
        skip_update_check,
    };

    let result = {
        #[cfg(target_os = "windows")]
        {
            let platform = aero_win::WindowsPlatform;
            platform.run(options)
        }
        #[cfg(not(target_os = "windows"))]
        {
            anyhow::bail!("Esta entrega suporta apenas Windows 10/11 64 bits.");
        }
    };

    return result;
}
