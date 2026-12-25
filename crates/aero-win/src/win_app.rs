use crate::dwm_frame::install_frameless_subclass;
use crate::theme::{apply_dwm_sequoia_style, resolve_is_dark};
use aero_core::blocker::AdBlocker;
use aero_core::error_page::mensagem_erro_navegacao;
use aero_core::nav::{display_url_for_bar, internal_to_webview_url, site_host};
use aero_core::{
    classificar_protocolo_externo, classify_address_input, decidir_permissao, descricao_permissao,
    eh_erro_certificado, import, mensagem_erro_certificado, normalize_host, AddressAction,
    AeroConfig, AeroDb, AeroStore, DecisaoPermissao, DownloadItem, ProtocoloExterno,
    SessionSnapshot, TabId, TabManager, TabState, ThemeMode,
};
use aero_platform::{BrowserPlatform, EngineKind, LaunchOptions};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path as FsPath, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Window, WindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON,
    COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED,
    COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED, COREWEBVIEW2_DOWNLOAD_STATE,
    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
    COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_PERMISSION_KIND,
    COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DENY,
    COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_ALWAYS_ALLOW,
    COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_CANCEL, ICoreWebView2_14, ICoreWebView2_18,
    ICoreWebView2_2, ICoreWebView2_19, ICoreWebView2_3, ICoreWebView2_4, ICoreWebView2_8,
    ICoreWebView2Deferral, ICoreWebView2DownloadOperation, ICoreWebView2PermissionRequestedEventArgs,
    ICoreWebView2PermissionRequestedEventArgs3, ICoreWebView2Settings4,
};
use webview2_com::{
    BytesReceivedChangedEventHandler, CapturePreviewCompletedHandler, DownloadStartingEventHandler,
    GetCookiesCompletedHandler, LaunchingExternalUriSchemeEventHandler,
    NavigationCompletedEventHandler, PermissionRequestedEventHandler,
    ServerCertificateErrorDetectedEventHandler, StateChangedEventHandler,
    TrySuspendCompletedHandler, WebResourceRequestedEventHandler,
};
use windows::core::{w, Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, StructuredStorage::CreateStreamOnHGlobal, CLSCTX_ALL, IStream,
    STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::Shell::{
    FileOpenDialog, FOLDERID_Downloads, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, IFileOpenDialog,
    KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellExecuteW, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageW, ShowWindow, SystemParametersInfoW, HTCAPTION, SPI_GETWORKAREA, SW_MINIMIZE,
    SW_SHOWNORMAL, WM_NCLBUTTONDOWN,
};
use wry::dpi::{PhysicalPosition, PhysicalSize, Position, Size};
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{
    NewWindowResponse, Rect, Theme, WebContext, WebView,
    WebViewBuilder, WebViewExtWindows,
};

const SHELL_HTML: &str = include_str!("../../aero/assets/shell.html");
const SHELL_CSS: &str = include_str!("../../aero/assets/shell.css");
const SHELL_JS: &str = include_str!("../../aero/assets/shell.js");

/// Atalhos capturados dentro das páginas para que Ctrl+L/T/W/F etc. funcionem
/// mesmo com o foco no conteúdo (não apenas na casca).
const CONTENT_SHORTCUTS_JS: &str = r#"
(function(){
  if (window.__aeroShellHooks) return;
  window.__aeroShellHooks = true;
  function post(action){
    try { window.chrome.webview.postMessage(JSON.stringify({type:'shortcut', action:action})); } catch(e){}
  }
  window.addEventListener('keydown', function(e){
    var ctrl = e.ctrlKey || e.metaKey;
    var k = (e.key || '').toLowerCase();
    var action = '';
    if (ctrl && !e.shiftKey && k === 't') action = 'new_tab';
    else if (ctrl && e.shiftKey && k === 't') action = 'reopen_closed';
    else if (ctrl && !e.shiftKey && k === 'w') action = 'close_tab';
    else if (ctrl && k === 'l') action = 'focus_address';
    else if (ctrl && k === 'f') action = 'find';
    else if (ctrl && k === 'r') action = 'reload';
    else if (ctrl && e.shiftKey && k === 'r') action = 'reload';
    else if (e.key === 'F5') action = 'reload';
    else if (!ctrl && e.altKey && e.key === 'ArrowLeft') action = 'back';
    else if (!ctrl && e.altKey && e.key === 'ArrowRight') action = 'forward';
    else if (ctrl && (k === '=' || k === '+')) action = 'zoom_in';
    else if (ctrl && (k === '-' || k === '_')) action = 'zoom_out';
    else if (ctrl && k === '0') action = 'zoom_reset';
    else if (ctrl && e.shiftKey && k === 'l') action = 'toggle_sidebar';
    else if (ctrl && e.shiftKey && k === 'o') action = 'overview';
    else if (ctrl && e.shiftKey && k === 'n') action = 'new_private';
    else if (ctrl && !e.shiftKey && k === 'n') action = 'new_window';
    else if (ctrl && k === 'j') action = 'downloads';
    else if (ctrl && k === ',') action = 'settings';
    if (action) { e.preventDefault(); e.stopPropagation(); post(action); }
  }, true);
})();
"#;

/// Gancho para o cofre de senhas (M3): só em HTTPS, envia o envio de formulário de
/// login para o Rust. O Rust só lê quando "Oferecer salvar senhas após login" está
/// ativo e nunca em janela privada nem em erro de certificado.
const CONTENT_LOGIN_HOOK_JS: &str = r#"
(function(){
  if (window.__aeroLoginHook) return;
  window.__aeroLoginHook = true;
  document.addEventListener('submit', function(e){
    try {
      if (location.protocol !== 'https:') return;
      var form = e.target;
      if (!form || form.tagName !== 'FORM') return;
      var pw = form.querySelector('input[type="password"]');
      if (!pw || !pw.value) return;
      var userEl = form.querySelector('input[type="email"], input[type="text"], input[autocomplete="username"]');
      var user = userEl ? String(userEl.value || '').trim() : '';
      var host = String(location.hostname || '').replace(/\.$/,'').toLowerCase().replace(/^www\./,'');
      if (!host) return;
      window.chrome.webview.postMessage(JSON.stringify({type:'login_submit', host:host, user:user, pass:String(pw.value)}));
    } catch(err) {}
  }, true);
})();
"#;

#[derive(Debug, Clone)]
enum AppEvent {
    Ipc(String),
    TabLoaded { tab_id: TabId, url: String },
    TabNavigateFailed { tab_id: TabId, url: String, status: i32 },
    TabTitle { tab_id: TabId, title: String },
    SnapshotReady { target_overlay: String, data_url: String },
    ContentIpc { tab_id: TabId, body: String },
    DownloadStarted { op_key: u64, url: String, path: String },
    DownloadProgress { op_key: u64, received: u64, total: u64 },
    DownloadState { op_key: u64, state: i32, reason: i32 },
    SuspendDone { tab_id: TabId, ok: bool },
    Blocked { tab_id: TabId, domain: String },
    OpenUrl { url: String },
    /// Erro de certificado HTTPS detectado (M4): a requisição já foi cancelada.
    CertError { tab_id: TabId, url: String, status: i32 },
    /// Página pediu permissão que precisa da decisão do usuário (M4).
    PermissionAsk { req_id: u64, tab_id: TabId, host: String, tipo: String },
    /// Pedido de abrir protocolo externo (mailto:, tel: …), sempre confirmado (M4).
    ExternalProtocol { tab_id: Option<TabId>, uri: String },
    ReadyPing,
    /// Resultado da consulta ao GitHub Releases (thread de rede).
    UpdateChecked { manual: bool, result: Result<aero_core::update::Verificacao, String> },
    /// Instalador baixado e conferido (caminho, SHA-256) ou erro.
    UpdateDownloaded { result: Result<(PathBuf, String), String> },
}

/// Erro mostrado no lugar da página (rede ou certificado).
#[derive(Debug, Clone)]
struct PageError {
    title: String,
    desc: String,
    /// "rede" | "certificado"
    kind: &'static str,
    host: String,
    url: String,
    /// Se o usuário pode escolher continuar (nunca para certificado revogado).
    can_proceed: bool,
}

/// Pedido de permissão aguardando resposta na casca (deferral do WebView2 aberto).
struct PendingPerm {
    tab_id: TabId,
    host: String,
    tipo: String,
    args: ICoreWebView2PermissionRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ShellCmd {
    ShellReady,
    WinClose,
    WinMin,
    WinMax,
    WinDrag,
    Layout { bar_h: i32, sidebar_w: i32, content_visible: bool },
    Back,
    Forward,
    Reload,
    Stop,
    Navigate { text: String },
    NewTab,
    NewPrivateWindow,
    NewWindow,
    CloseTab { id: u64 },
    ActivateTab { id: u64 },
    ReorderTab { id: u64, to_index: usize },
    ReopenClosed,
    Suggest { query: String },
    AddBookmark { title: String, url: String },
    RemoveBookmark { id: u64 },
    ToggleReading { title: String, url: String },
    ClearHistory,
    CreateGroup { nome: String },
    DeleteGroup { id: u64 },
    SwitchGroup { id: Option<u64> },
    ToggleSiteBlocker { domain: String },
    UpdateConfig { patch: serde_json::Value },
    RequestSnapshot { target_overlay: String },
    Find { query: String, forward: bool },
    FindClear,
    Zoom { delta: i32 },
    UpdateBookmark { id: u64, title: String, url: String },
    DuplicateTab { id: u64 },
    TogglePin { id: u64 },
    OpenDownload { path: String, reveal: bool },
    ClearSiteData { domain: String },
    ChooseWallpaper,
    ImportFavorites,
    ChooseDownloadFolder,
    DownloadAction { id: u64, action: String },
    VaultAdd { domain: String, usuario: String, senha: String },
    VaultReveal { id: i64 },
    VaultCopy { id: i64 },
    VaultDelete { id: i64 },
    ConfirmSavePassword { accept: bool },
    CertProceed,
    CertGoBack,
    PermissionAnswer { id: u64, allow: bool, remember: bool },
    ExternalAnswer { id: u64, accept: bool },
    SetSitePermission { domain: String, kind: String, value: String },
    UpdateFromFile,
    ConfirmUpdate { accept: bool },
    CheckUpdates,
    DownloadUpdate,
    InstallUpdate,
    OpenReleasePage,
    RemoveSitePermission { domain: String },
}

#[derive(Debug, Serialize)]
struct ShellSuggestion {
    kind: String,
    title: String,
    url: String,
}

#[derive(Default)]
struct LayoutState {
    bar_h_logical: i32,
    sidebar_w_logical: i32,
    content_visible: bool,
}

struct AppState {
    tabs: TabManager,
    config: AeroConfig,
    store: AeroStore,
    blocker: AdBlocker,
    private_mode: bool,
    focused: bool,
    layout: LayoutState,
    error_state: Option<PageError>,
    tab_errors: HashMap<TabId, PageError>,
    /// Hosts em que o usuário escolheu continuar apesar do certificado inválido.
    /// Só vale nesta execução (nunca é salvo) e bloqueia senhas nesses hosts.
    cert_bypass: HashSet<String>,
    cert_pending: HashMap<TabId, (String, String, i32, Instant)>,
    pending_perms: Rc<RefCell<HashMap<u64, PendingPerm>>>,
    perm_seq: Rc<Cell<u64>>,
    pending_external: HashMap<u64, String>,
    external_seq: u64,
    external_block_at: HashMap<TabId, Instant>,
    last_dark: Option<bool>,
    pending_update: Option<PathBuf>,
    update_release: Option<aero_core::update::ReleaseOficial>,
    update_ready: Option<(PathBuf, String)>,
    update_busy: bool,
    last_active: HashMap<TabId, Instant>,
    find_query: String,
    find_total: u32,
    find_current: u32,
    pending_view: Option<String>,
    bench_suspend_after_secs: Option<u64>,
    db: Option<Rc<AeroDb>>,
    pending_login: Option<(TabId, String, String, String)>,
    download_ops: Rc<RefCell<HashMap<u64, ICoreWebView2DownloadOperation>>>,
    download_seq: Rc<Cell<u64>>,
    download_by_item: HashMap<u64, u64>,
    last_download_push: Instant,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub struct WindowsPlatform;

impl BrowserPlatform for WindowsPlatform {
    fn engine_kind(&self) -> EngineKind {
        EngineKind::WebView2
    }

    fn run(self, options: LaunchOptions) -> Result<()> {
        let start_time = Instant::now();
        options.profile.ensure_dirs()?;

        let mut config = if options.private_mode {
            AeroConfig::default()
        } else {
            AeroConfig::load(&options.profile.config_file)
        };
        if let Some(ft) = options.force_theme {
            config.tema = ft;
        }
        if options.bench_no_suspend {
            config.suspensao_ativa = false;
        }
        // Banco local versionado (SQLite): substitui dados.json, migrando-o uma única vez.
        let db: Option<Rc<AeroDb>> = if options.private_mode {
            None
        } else {
            match AeroDb::open(&options.profile.db_file) {
                Ok(db) => Some(Rc::new(db)),
                Err(e) => {
                    tracing::warn!(error = %e, "falha ao abrir aero.db; usando dados.json");
                    None
                }
            }
        };
        let store = if options.private_mode {
            AeroStore::default()
        } else if let Some(db) = &db {
            match db.load_store_migrating_legacy(&options.profile.store_file) {
                Ok((s, migrated)) => {
                    if migrated {
                        tracing::info!("dados.json legado migrado para aero.db");
                    }
                    s
                }
                Err(e) => {
                    tracing::warn!(error = %e, "falha ao ler aero.db; usando dados.json");
                    AeroStore::load(&options.profile.store_file)
                }
            }
        } else {
            AeroStore::load(&options.profile.store_file)
        };

        let mut tabs = TabManager::new();
        let should_restore = !options.private_mode
            && !options.skip_restore
            && options.initial_url == "aero://nova-aba"
            && options.extra_urls.is_empty()
            && config.abrir_ao_iniciar == "sessao-anterior"
            && options.profile.session_file.exists();

        if should_restore {
            if let Ok(raw) = std::fs::read_to_string(&options.profile.session_file) {
                if let Ok(snap) = serde_json::from_str::<SessionSnapshot>(&raw) {
                    if !snap.tabs.is_empty() {
                        tabs.restore(snap);
                    }
                }
            }
        }
        if tabs.tabs.is_empty() {
            tabs.open_tab(&options.initial_url, true);
            for u in &options.extra_urls {
                tabs.open_tab(u, false);
            }
        }

        let is_dark = if options.private_mode {
            true
        } else {
            resolve_is_dark(config.tema)
        };

        let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
        let proxy = event_loop.create_proxy();

        let window = WindowBuilder::new()
            .with_title(if options.private_mode {
                "Aero — Navegação Privada"
            } else {
                "Aero"
            })
            .with_inner_size(LogicalSize::new(1240.0, 780.0))
            .with_min_inner_size(LogicalSize::new(560.0, 420.0))
            .with_decorations(false)
            .with_visible(false)
            .build(&event_loop)
            .context("Falha ao criar janela frameless do Aero")?;
        clamp_window_to_work_area(&window);

        let hwnd = HWND(window.hwnd() as *mut _);
        install_frameless_subclass(hwnd);
        apply_dwm_sequoia_style(hwnd, is_dark, config.efeito_translucido);

        // Ambiente WebView2 compartilhado por shell + todas as abas deste perfil.
        let mut web_context = WebContext::new(Some(options.profile.webview_data_dir.clone()));

        let size = window.inner_size();
        let proxy_ipc = proxy.clone();
        let wallpaper_profile = options.profile.clone();
        let shell_wv = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_url("http://aero-shell.localhost/shell.html")
            .with_bounds(Rect {
                position: Position::Physical(PhysicalPosition::new(0, 0)),
                size: Size::Physical(PhysicalSize::new(size.width.max(1), size.height.max(1))),
            })
            .with_custom_protocol("aero-shell".into(), move |_id, request| {
                let path = request.uri().path();
                if path == "/wallpaper" {
                    let query = request.uri().query().unwrap_or("");
                    let file = query
                        .split('&')
                        .find_map(|kv| kv.strip_prefix("f="))
                        .unwrap_or("");
                    let safe = !file.is_empty()
                        && file.len() < 80
                        && file
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
                        && !file.contains("..");
                    let resp = if safe {
                        let p = wallpaper_profile.root_dir.join("wallpaper").join(file);
                        match std::fs::metadata(&p) {
                            Ok(m) if m.len() <= 16 * 1024 * 1024 => match std::fs::read(&p) {
                                Ok(bytes) => {
                                    let ext = p
                                        .extension()
                                        .and_then(|e| e.to_str())
                                        .unwrap_or("")
                                        .to_ascii_lowercase();
                                    let ct = match ext.as_str() {
                                        "png" => "image/png",
                                        "webp" => "image/webp",
                                        "bmp" => "image/bmp",
                                        "gif" => "image/gif",
                                        _ => "image/jpeg",
                                    };
                                    Response::builder()
                                        .header(CONTENT_TYPE, ct)
                                        .header("Cache-Control", "no-store")
                                        .body(Cow::Owned(bytes))
                                        .unwrap()
                                }
                                Err(_) => Response::builder()
                                    .status(404)
                                    .body(Cow::Borrowed(&b""[..]))
                                    .unwrap(),
                            },
                            _ => Response::builder()
                                .status(404)
                                .body(Cow::Borrowed(&b""[..]))
                                .unwrap(),
                        }
                    } else {
                        Response::builder()
                            .status(404)
                            .body(Cow::Borrowed(&b""[..]))
                            .unwrap()
                    };
                    return resp;
                }
                let (ct, body): (&str, &'static [u8]) = match path {
                    "/shell.css" => ("text/css; charset=utf-8", SHELL_CSS.as_bytes()),
                    "/shell.js" => ("application/javascript; charset=utf-8", SHELL_JS.as_bytes()),
                    _ => ("text/html; charset=utf-8", SHELL_HTML.as_bytes()),
                };
                Response::builder()
                    .header(CONTENT_TYPE, ct)
                    .body(Cow::Borrowed(body))
                    .unwrap()
            })
            .with_ipc_handler(move |req| {
                let _ = proxy_ipc.send_event(AppEvent::Ipc(req.body().to_string()));
            })
            .build_as_child(&window)
            .context("Falha ao inicializar camada visual do Aero no WebView2")?;

        let _ = shell_wv.set_theme(if is_dark { Theme::Dark } else { Theme::Light });
        window.set_visible(true);

        let initial_last_active: HashMap<TabId, Instant> = tabs
            .tabs
            .iter()
            .map(|t| (t.id, Instant::now()))
            .collect();
        let app_state = Rc::new(RefCell::new(AppState {
            tabs,
            config,
            store,
            blocker: AdBlocker::new_offline(),
            private_mode: options.private_mode,
            focused: true,
            layout: LayoutState {
                bar_h_logical: 52,
                sidebar_w_logical: 0,
                content_visible: false,
            },
            error_state: None,
            tab_errors: HashMap::new(),
            cert_bypass: HashSet::new(),
            cert_pending: HashMap::new(),
            pending_perms: Rc::new(RefCell::new(HashMap::new())),
            perm_seq: Rc::new(Cell::new(0)),
            pending_external: HashMap::new(),
            external_seq: 0,
            external_block_at: HashMap::new(),
            last_dark: Some(is_dark),
            pending_update: None,
            update_release: None,
            update_ready: None,
            update_busy: false,
            last_active: initial_last_active,
            find_query: String::new(),
            find_total: 0,
            find_current: 0,
            pending_view: None,
            bench_suspend_after_secs: options.bench_suspend_after_secs,
            db,
            pending_login: None,
            download_ops: Rc::new(RefCell::new(HashMap::new())),
            download_seq: Rc::new(Cell::new(0)),
            download_by_item: HashMap::new(),
            last_download_push: Instant::now() - Duration::from_secs(5),
        }));

        let content_views: Rc<RefCell<HashMap<TabId, WebView>>> =
            Rc::new(RefCell::new(HashMap::new()));
        let web_context_ref = Rc::new(RefCell::new(web_context));
        let shell_opt: Rc<RefCell<Option<WebView>>> = Rc::new(RefCell::new(Some(shell_wv)));

        let bench_file = options.bench_ready_file.clone();
        let skip_update_check = options.skip_update_check;
        let auto_close_ms = options.auto_close_after_ms;
        let ready_reported = Rc::new(RefCell::new(false));
        let ready_instant: Rc<RefCell<Option<Instant>>> = Rc::new(RefCell::new(None));
        let last_block_push = Rc::new(RefCell::new(Instant::now() - Duration::from_secs(5)));
        let initial_view = options.initial_view.clone();
        let profile = options.profile.clone();
        let eager_tabs = options.eager_tabs;

        event_loop.run(move |event, _, control_flow| {
            let suspend_enabled = {
                let st = app_state.borrow();
                st.config.suspensao_ativa && st.tabs.tabs.len() > 1
            };
            *control_flow = if let Some(ms) = auto_close_ms {
                if let Some(at) = *ready_instant.borrow() {
                    let deadline = at + Duration::from_millis(ms);
                    if Instant::now() >= deadline {
                        {
                            let mut st = app_state.borrow_mut();
                            if st.config.limpar_downloads_ao_fechar {
                                st.store.downloads.clear();
                            }
                        }
                        persist_all(&app_state.borrow(), &profile);
                        shutdown_all(&shell_opt, &content_views, &profile, app_state.borrow().private_mode);
                        ControlFlow::Exit
                    } else {
                        ControlFlow::WaitUntil(deadline)
                    }
                } else {
                    ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(120))
                }
            } else if suspend_enabled {
                ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(2000))
            } else {
                ControlFlow::Wait
            };

            match event {
                Event::UserEvent(app_ev) => match app_ev {
                    AppEvent::UpdateChecked { manual, result } => {
                        app_state.borrow_mut().update_busy = false;
                        match result {
                            Ok(aero_core::update::Verificacao::Atualizado { atual, publicada }) => {
                                tracing::info!(%atual, %publicada, "atualização: já está na versão mais recente");
                                if manual {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message": format!("Você já está na versão mais recente ({atual}).")}));
                                }
                            }
                            Ok(aero_core::update::Verificacao::NovaVersao(rel)) => {
                                tracing::info!(versao = %rel.versao, "atualização disponível");
                                let notas = aero_core::update::resumir_notas(&rel.notas, 600);
                                let cmd = json!({
                                    "type": "command",
                                    "command": "update_available",
                                    "versao": rel.versao.to_string(),
                                    "atual": crate::update_github::VERSAO_ATUAL,
                                    "tamanho": rel.instalador.tamanho,
                                    "notas": notas,
                                    "portatil": crate::update_github::eh_portatil(),
                                });
                                app_state.borrow_mut().update_release = Some(rel);
                                eval_shell(&shell_opt, &cmd);
                            }
                            Err(msg) => {
                                tracing::info!(erro = %msg, "verificação de atualização falhou");
                                if manual {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                }
                            }
                        }
                    }
                    AppEvent::UpdateDownloaded { result } => {
                        app_state.borrow_mut().update_busy = false;
                        match result {
                            Ok((caminho, hash)) => {
                                let versao = app_state.borrow().update_release.as_ref().map(|r| r.versao.to_string()).unwrap_or_default();
                                tracing::info!(%hash, "instalador da atualização baixado e conferido");
                                app_state.borrow_mut().update_ready = Some((caminho, hash));
                                eval_shell(&shell_opt, &json!({"type":"command","command":"update_ready","versao": versao}));
                            }
                            Err(msg) => {
                                tracing::info!(erro = %msg, "download da atualização recusado");
                                eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                            }
                        }
                    }
                    AppEvent::ReadyPing => {
                        if !*ready_reported.borrow() {
                            *ready_reported.borrow_mut() = true;
                            let elapsed = start_time.elapsed().as_millis();
                            *ready_instant.borrow_mut() = Some(Instant::now());
                            if let Some(p) = &bench_file {
                                let _ = std::fs::write(p, format!("{elapsed}"));
                            }
                            tracing::info!(elapsed_ms = elapsed, "aero sequoia pronto");
                            let auto_check = {
                                let st = app_state.borrow();
                                st.config.verificar_atualizacoes && !st.private_mode
                            } && !skip_update_check
                                && bench_file.is_none()
                                && auto_close_ms.is_none();
                            if auto_check {
                                start_update_check(&proxy, false, Duration::from_secs(8));
                            }
                        }
                    }
                    AppEvent::TabLoaded { tab_id, url } => {
                        let shown = display_url_for_bar(&url);
                        let mut zoom_to_apply: Option<u32> = None;
                        let (should_ping, is_active) = {
                            let mut st = app_state.borrow_mut();
                            let active = st.tabs.active_id == Some(tab_id);
                            let mut title_copy = String::new();
                            let host = site_host(&url);
                            let mut zoom_for_tab: Option<u32> = None;
                            if let Some(h) = host.as_deref() {
                                if !st.private_mode {
                                    zoom_for_tab = Some(st.store.site_zoom(h).unwrap_or(100));
                                }
                            }
                            if let Some(t) = st.tabs.get_mut(tab_id) {
                                t.url = shown.clone();
                                t.is_loading = false;
                                title_copy = t.title.clone();
                                if let Some(z) = zoom_for_tab {
                                    t.zoom_pct = z;
                                    zoom_to_apply = Some(z);
                                }
                            }
                            if !st.private_mode && !shown.is_empty() && !shown.starts_with("aero://") {
                                st.store.record_visit(&shown, &title_copy, &local_timestamp());
                            }
                            st.tab_errors.remove(&tab_id);
                            if active {
                                st.error_state = None;
                            }
                            (active, active)
                        };
                        if let Some(z) = zoom_to_apply {
                            if let Some(wv) = content_views.borrow().get(&tab_id) {
                                let _ = wv.zoom(z as f64 / 100.0);
                            }
                        }
                        // Filtragem cosmética real (M2): esconde seletores da lista offline na página.
                        let cosmetic = {
                            let st = app_state.borrow();
                            let host = site_host(&url).unwrap_or_default();
                            if host.is_empty() || !st.config.is_blocker_enabled_for(&host) {
                                String::new()
                            } else {
                                st.blocker.script_cosmetico(&url)
                            }
                        };
                        if !cosmetic.is_empty() {
                            if let Some(wv) = content_views.borrow().get(&tab_id) {
                                let _ = wv.evaluate_script(&cosmetic);
                            }
                        }
                        // Preenchimento automático do cofre (M3): só HTTPS, domínio exato,
                        // nunca em janela privada e nunca após erro de certificado/navegação.
                        let autofill = {
                            let st = app_state.borrow();
                            let cert_inseguro = site_host(&url)
                                .map(|h| st.cert_bypass.contains(&h))
                                .unwrap_or(true);
                            if st.private_mode
                                || !st.config.preencher_senhas_auto
                                || !url.starts_with("https://")
                                || cert_inseguro
                            {
                                None
                            } else if let (Some(db), Some(host)) = (&st.db, site_host(&url)) {
                                db.vault_find_by_domain(&host)
                                    .ok()
                                    .and_then(|recs| recs.into_iter().next())
                                    .and_then(|rec| crate::vault::decrypt_payload(&rec.blob).ok())
                                    .map(|pay| {
                                        aero_core::build_autofill_script(&host, &pay.usuario, &pay.senha)
                                    })
                            } else {
                                None
                            }
                        };
                        if let Some(script) = autofill {
                            if let Some(wv) = content_views.borrow().get(&tab_id) {
                                let _ = wv.evaluate_script(&script);
                            }
                        }
                        sync_tab_history(tab_id, &app_state, &content_views);
                        if is_active {
                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            let pending = app_state.borrow_mut().pending_view.take();
                            if let Some(view) = pending {
                                eval_shell(
                                    &shell_opt,
                                    &json!({
                                        "type": "command",
                                        "command": "open_overlay",
                                        "overlay": view
                                    }),
                                );
                            }
                        }
                        if should_ping {
                            let _ = proxy.send_event(AppEvent::ReadyPing);
                        }
                    }
                    AppEvent::TabNavigateFailed { tab_id, url, status } => {
                        tracing::info!(status, url = %url, "navegação falhou");
                        // Navegação para protocolo externo cancelada pelo Aero (a confirmação já
                        // foi mostrada): a página atual continua, sem painel de erro.
                        let externo_recente = app_state
                            .borrow_mut()
                            .external_block_at
                            .remove(&tab_id)
                            .is_some_and(|at| at.elapsed() < Duration::from_secs(3));
                        if externo_recente && !app_state.borrow().cert_pending.contains_key(&tab_id) {
                            if let Some(t) = app_state.borrow_mut().tabs.get_mut(tab_id) {
                                t.is_loading = false;
                            }
                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            let _ = proxy.send_event(AppEvent::ReadyPing);
                            return;
                        }
                        let shown = display_url_for_bar(&url);
                        let is_active = {
                            let mut st = app_state.borrow_mut();
                            // Erro de certificado (M4): o evento próprio chega antes da falha da
                            // navegação; usa o host/URL dele para o aviso bloqueante.
                            let failed_host = site_host(&url).unwrap_or_default();
                            let cert = st.cert_pending.remove(&tab_id).filter(|(h, _, _, at)| {
                                at.elapsed() < Duration::from_secs(15)
                                    && (failed_host.is_empty()
                                        || h == &failed_host
                                        || eh_erro_certificado(status)
                                        || matches!(status, 9 | 10 | 14))
                            });
                            let page_error = if let Some((h, u, s, _)) = cert {
                                let (title, desc) = mensagem_erro_certificado(s, &h);
                                PageError { title, desc, kind: "certificado", host: h, url: u, can_proceed: s != 4 }
                            } else if eh_erro_certificado(status) {
                                let (title, desc) = mensagem_erro_certificado(status, &failed_host);
                                PageError {
                                    title,
                                    desc,
                                    kind: "certificado",
                                    host: failed_host.clone(),
                                    url: url.clone(),
                                    can_proceed: status != 4 && !failed_host.is_empty(),
                                }
                            } else {
                                let (title, desc) = mensagem_erro_navegacao(status);
                                PageError { title, desc, kind: "rede", host: failed_host.clone(), url: url.clone(), can_proceed: false }
                            };
                            let active = st.tabs.active_id == Some(tab_id);
                            if let Some(t) = st.tabs.get_mut(tab_id) {
                                if !shown.is_empty() {
                                    t.url = shown;
                                }
                                t.is_loading = false;
                            }
                            st.tab_errors.insert(tab_id, page_error.clone());
                            if st.pending_login.as_ref().map(|(t, _, _, _)| *t) == Some(tab_id) {
                                st.pending_login = None;
                            }
                            if active {
                                st.error_state = Some(page_error);
                            }
                            active
                        };
                        if is_active {
                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            let _ = proxy.send_event(AppEvent::ReadyPing);
                        }
                    }
                    AppEvent::TabTitle { tab_id, title } => {
                        let is_active = {
                            let mut st = app_state.borrow_mut();
                            if let Some(t) = st.tabs.get_mut(tab_id) {
                                t.title = title.clone();
                            }
                            st.tabs.active_id == Some(tab_id)
                        };
                        if is_active {
                            let priv_mode = app_state.borrow().private_mode;
                            if priv_mode {
                                window.set_title(&format!("{title} — Aero Privada"));
                            } else {
                                window.set_title(&format!("{title} — Aero"));
                            }
                        }
                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                    }
                    AppEvent::SnapshotReady { target_overlay, data_url } => {
                        let payload = json!({
                            "type": "snapshot",
                            "target_overlay": target_overlay,
                            "data_url": data_url,
                        });
                        eval_shell(&shell_opt, &payload);
                    }
                    AppEvent::SuspendDone { tab_id, ok } => {
                        if ok {
                            if let Some(t) = app_state.borrow_mut().tabs.get_mut(tab_id) {
                                if t.state == TabState::Background {
                                    t.state = TabState::Suspended;
                                }
                            }
                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                        } else if let Some(wv) = content_views.borrow().get(&tab_id) {
                            // Fallback documentado: TrySuspend falhou, usa alvo de memória baixo.
                            set_memory_target(wv, true);
                        }
                    }
                    AppEvent::Blocked { tab_id, domain } => {
                        {
                            let mut st = app_state.borrow_mut();
                            if let Some(t) = st.tabs.get_mut(tab_id) {
                                t.blocked_count = t.blocked_count.saturating_add(1);
                            }
                            if !st.private_mode {
                                st.store.record_blocked(&domain, 1, &local_timestamp());
                            }
                        }
                        let mut last = last_block_push.borrow_mut();
                        if last.elapsed() >= Duration::from_millis(350) {
                            *last = Instant::now();
                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                        }
                    }
                    AppEvent::DownloadStarted { op_key, url, path } => {
                        let filename = FsPath::new(&path)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "download".to_string());
                        let lower = filename.to_ascii_lowercase();
                        let dangerous = [".exe", ".msi", ".bat", ".cmd", ".scr", ".ps1", ".vbs", ".js"]
                            .iter()
                            .any(|ext| lower.ends_with(ext));
                        {
                            let mut st = app_state.borrow_mut();
                            let id = st.store.next_id;
                            st.store.next_id += 1;
                            let item = DownloadItem {
                                id,
                                filename,
                                url,
                                path,
                                received_bytes: 0,
                                total_bytes: 0,
                                state: "em-andamento".into(),
                                dangerous,
                            };
                            st.store.downloads.insert(0, item);
                            st.download_by_item.insert(id, op_key);
                        }
                        persist_store(&app_state.borrow(), &profile);
                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                    }
                    AppEvent::DownloadProgress { op_key, received, total } => {
                        let changed = {
                            let mut st = app_state.borrow_mut();
                            if let Some(item_id) = st
                                .download_by_item
                                .iter()
                                .find_map(|(k, v)| if *v == op_key { Some(*k) } else { None })
                            {
                                if let Some(d) = st.store.downloads.iter_mut().find(|d| d.id == item_id) {
                                    if d.state == "em-andamento" {
                                        d.received_bytes = received;
                                        if total > 0 {
                                            d.total_bytes = total;
                                        }
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            } else {
                                false
                            }
                        };
                        if changed {
                            let mut should_push = false;
                            {
                                let mut st = app_state.borrow_mut();
                                if st.last_download_push.elapsed() >= Duration::from_millis(250) {
                                    st.last_download_push = Instant::now();
                                    should_push = true;
                                }
                            }
                            if should_push {
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                        }
                    }
                    AppEvent::DownloadState { op_key, state, reason } => {
                        {
                            let mut st = app_state.borrow_mut();
                            let item_id = st
                                .download_by_item
                                .iter()
                                .find_map(|(k, v)| if *v == op_key { Some(*k) } else { None });
                            if let Some(item_id) = item_id {
                                // Pausar gera INTERRUPTED com USER_PAUSED: continua retomável,
                                // por isso não conta como finalizado e mantém a operação no mapa.
                                let completed = state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED.0;
                                let paused = state == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0
                                    && reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED.0;
                                let canceled = state == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0
                                    && reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED.0;
                                let in_progress = state == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS.0;
                                let failed = state == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED.0
                                    && !paused
                                    && !canceled;
                                let finished = completed || canceled || failed;
                                if let Some(d) = st.store.downloads.iter_mut().find(|d| d.id == item_id) {
                                    if completed {
                                        d.state = "concluido".into();
                                        let size = std::fs::metadata(&d.path).map(|m| m.len()).unwrap_or(0);
                                        d.received_bytes = size;
                                        d.total_bytes = size;
                                    } else if paused {
                                        d.state = "pausado".into();
                                    } else if canceled {
                                        d.state = "cancelado".into();
                                    } else if failed {
                                        d.state = "erro".into();
                                    } else if in_progress {
                                        d.state = "em-andamento".into();
                                    }
                                }
                                if finished {
                                    st.download_by_item.remove(&item_id);
                                    st.download_ops.borrow_mut().remove(&op_key);
                                }
                            }
                        }
                        persist_store(&app_state.borrow(), &profile);
                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                    }
                    AppEvent::ContentIpc { tab_id, body } => {
                        let Ok(msg) = serde_json::from_str::<serde_json::Value>(&body) else {
                            return;
                        };
                        match msg.get("type").and_then(|v| v.as_str()) {
                            Some("find_count") => {
                                let total = msg.get("total").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                                let text = {
                                    let mut st = app_state.borrow_mut();
                                    st.find_total = total;
                                    if total == 0 {
                                        st.find_current = 0;
                                    } else {
                                        st.find_current = st.find_current.clamp(1, total);
                                    }
                                    format!("{}/{}", st.find_current, st.find_total)
                                };
                                eval_shell(&shell_opt, &json!({"type": "find_count", "text": text}));
                            }
                            Some("shortcut") => {
                                if let Some(action) = msg.get("action").and_then(|v| v.as_str()) {
                                    let _ = tab_id;
                                    eval_shell(
                                        &shell_opt,
                                        &json!({"type": "command", "command": "shortcut", "action": action}),
                                    );
                                }
                            }
                            Some("login_submit") => {
                                let host = normalize_host(
                                    msg.get("host").and_then(|v| v.as_str()).unwrap_or(""),
                                );
                                let user = msg
                                    .get("user")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .trim()
                                    .to_string();
                                let pass = msg
                                    .get("pass")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                if host.is_empty()
                                    || host.len() > 255
                                    || user.len() > 512
                                    || pass.is_empty()
                                    || pass.len() > 2048
                                {
                                    return;
                                }
                                {
                                    let mut st = app_state.borrow_mut();
                                    if st.private_mode
                                        || !st.config.salvar_senhas_ativo
                                        || st.tab_errors.contains_key(&tab_id)
                                        || st.cert_bypass.contains(&host)
                                    {
                                        return;
                                    }
                                    let Some(db) = st.db.clone() else {
                                        return;
                                    };
                                    let tab_url = st
                                        .tabs
                                        .get(tab_id)
                                        .map(|t| t.url.clone())
                                        .unwrap_or_default();
                                    if !tab_url.starts_with("https://") {
                                        return;
                                    }
                                    if site_host(&tab_url).map(|h| normalize_host(&h)).as_deref()
                                        != Some(host.as_str())
                                    {
                                        return;
                                    }
                                    if let Some((pt, pd, pu, _)) = &st.pending_login {
                                        if *pt == tab_id && *pd == host && *pu == user {
                                            return;
                                        }
                                    }
                                    if let Ok(recs) = db.vault_find_by_domain(&host) {
                                        for rec in recs {
                                            if let Ok(pl) = crate::vault::decrypt_payload(&rec.blob) {
                                                if pl.usuario == user && pl.senha == pass {
                                                    return;
                                                }
                                            }
                                        }
                                    }
                                    st.pending_login = Some((tab_id, host.clone(), user.clone(), pass));
                                }
                                eval_shell(
                                    &shell_opt,
                                    &json!({
                                        "type": "command",
                                        "command": "propose_save_password",
                                        "domain": host,
                                        "usuario": user
                                    }),
                                );
                            }
                            _ => {}
                        }
                    }
                    AppEvent::OpenUrl { url } => {
                        if aero_core::is_external_scheme(&url) {
                            let _ = proxy.send_event(AppEvent::ExternalProtocol { tab_id: None, uri: url });
                        } else if is_web_url(&url) {
                            let nid = {
                                let mut st = app_state.borrow_mut();
                                let id = st.tabs.open_tab(url.clone(), true);
                                st.last_active.insert(id, Instant::now());
                                if let Some(t) = st.tabs.get_mut(id) {
                                    t.last_active_ms = now_ms();
                                }
                                id
                            };
                            ensure_content_tab(
                                nid,
                                &url,
                                &window,
                                &web_context_ref,
                                &content_views,
                                &proxy,
                                &app_state,
                            );
                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                        }
                    }
                    AppEvent::CertError { tab_id, url, status } => {
                        let host = site_host(&url).unwrap_or_default();
                        tracing::warn!(status, host = %host, "certificado inválido: requisição cancelada");
                        app_state
                            .borrow_mut()
                            .cert_pending
                            .insert(tab_id, (host, url, status, Instant::now()));
                    }
                    AppEvent::PermissionAsk { req_id, tab_id, host, tipo } => {
                        let (exists, private) = {
                            let st = app_state.borrow();
                            (st.tabs.get(tab_id).is_some(), st.private_mode)
                        };
                        if !exists {
                            answer_permission(&app_state, req_id, false);
                        } else {
                            let lembravel = aero_core::security::PERMISSOES_PERSISTIDAS.contains(&tipo.as_str());
                            eval_shell(
                                &shell_opt,
                                &json!({
                                    "type": "command",
                                    "command": "ask_permission",
                                    "id": req_id,
                                    "host": host,
                                    "tipo": tipo,
                                    "desc": descricao_permissao(&tipo),
                                    "lembravel": lembravel,
                                    "private": private,
                                }),
                            );
                        }
                    }
                    AppEvent::ExternalProtocol { tab_id, uri } => {
                        if let Some(t) = tab_id {
                            app_state.borrow_mut().external_block_at.insert(t, Instant::now());
                        }
                        match classificar_protocolo_externo(&uri) {
                            ProtocoloExterno::Proibido { motivo } => {
                                eval_shell(&shell_opt, &json!({"type": "toast", "message": motivo}));
                            }
                            ProtocoloExterno::PedirConfirmacao { esquema, uri } => {
                                let (id, origem) = {
                                    let mut st = app_state.borrow_mut();
                                    if st.pending_external.values().any(|u| *u == uri)
                                        || st.pending_external.len() >= 3
                                    {
                                        return;
                                    }
                                    st.external_seq += 1;
                                    let id = st.external_seq;
                                    st.pending_external.insert(id, uri.clone());
                                    let origem = tab_id
                                        .and_then(|t| st.tabs.get(t))
                                        .and_then(|t| site_host(&t.url))
                                        .unwrap_or_default();
                                    (id, origem)
                                };
                                eval_shell(
                                    &shell_opt,
                                    &json!({
                                        "type": "command",
                                        "command": "ask_external",
                                        "id": id,
                                        "uri": uri,
                                        "esquema": esquema,
                                        "origem": origem,
                                    }),
                                );
                            }
                        }
                    }
                    AppEvent::Ipc(raw) => {
                        let Ok(cmd) = serde_json::from_str::<ShellCmd>(&raw) else {
                            return;
                        };
                        match cmd {
                            ShellCmd::ShellReady => {
                                // Se a aba inicial for externa, cria o WebView de conteúdo agora.
                                let active_opt = app_state.borrow().tabs.active().cloned();
                                let active_is_web = active_opt
                                    .as_ref()
                                    .map(|t| is_web_url(&t.url))
                                    .unwrap_or(false);
                                let mut force_ov: Option<&str> = None;
                                let mut pending: Option<String> = None;
                                if let Some(view) = initial_view.as_deref() {
                                    match view {
                                        "sidebar" | "sidebar-favoritos" | "sidebar-downloads" | "sidebar-senhas" => {
                                            let section = match view {
                                                "sidebar-downloads" => "downloads",
                                                "sidebar-senhas" => "senhas",
                                                _ => "favoritos",
                                            };
                                            app_state.borrow_mut().layout.sidebar_w_logical = 264;
                                            let js = json!({
                                                "type": "state",
                                                "state": {
                                                    "sidebar_open": true,
                                                    "sidebar_section": section,
                                                }
                                            });
                                            eval_shell(&shell_opt, &js);
                                        }
                                        "overview" | "privacy" | "menu" | "downloads" | "customize" => {
                                            if active_is_web {
                                                pending = Some(view.to_string());
                                            } else {
                                                force_ov = Some(match view {
                                                    "overview" => "overview",
                                                    "privacy" => "privacy",
                                                    "menu" => "menu",
                                                    "customize" => "customize",
                                                    _ => "downloads",
                                                });
                                            }
                                        }
                                        "find" => {
                                            eval_shell(&shell_opt, &json!({"type":"command","command":"shortcut","action":"find"}));
                                        }
                                        "confirmar" => {
                                            eval_shell(&shell_opt, &json!({"type":"command","command":"demo_confirm"}));
                                        }
                                        "tabmenu" => {
                                            eval_shell(&shell_opt, &json!({"type":"command","command":"demo_tabmenu"}));
                                        }
                                        "settings" => force_ov = Some("settings"),
                                        "settings-aparencia" => {
                                            eval_shell(&shell_opt, &json!({"type":"state","state":{"settings_section":"geral"}}));
                                            force_ov = Some("settings");
                                        }
                                        "settings-abas" => {
                                            eval_shell(&shell_opt, &json!({"type":"state","state":{"settings_section":"abas"}}));
                                            force_ov = Some("settings");
                                        }
                                        "settings-privacidade" => {
                                            eval_shell(&shell_opt, &json!({"type":"state","state":{"settings_section":"privacidade"}}));
                                            force_ov = Some("settings");
                                        }
                                        "settings-avancado" => {
                                            eval_shell(&shell_opt, &json!({"type":"state","state":{"settings_section":"avancado"}}));
                                            force_ov = Some("settings");
                                        }
                                        "settings-senhas" => {
                                            eval_shell(&shell_opt, &json!({"type":"state","state":{"settings_section":"senhas"}}));
                                            force_ov = Some("settings");
                                        }
                                        "settings-autopreenchimento" => {
                                            eval_shell(&shell_opt, &json!({"type":"state","state":{"settings_section":"autopreenchimento"}}));
                                            force_ov = Some("settings");
                                        }
                                        "salvar-senha" => {
                                            eval_shell(
                                                &shell_opt,
                                                &json!({
                                                    "type": "command",
                                                    "command": "propose_save_password",
                                                    "domain": "github.com",
                                                    "usuario": "joao@exemplo.com"
                                                }),
                                            );
                                        }
                                        _ => {}
                                    }
                                }
                                app_state.borrow_mut().pending_view = pending;
                                push_state_to_shell(&shell_opt, &app_state.borrow(), force_ov, false);
                                let mut started_web = false;
                                if let Some(t) = active_opt {
                                    if is_web_url(&t.url) {
                                        ensure_content_tab(
                                            t.id,
                                            &t.url,
                                            &window,
                                            &web_context_ref,
                                            &content_views,
                                            &proxy,
                                            &app_state,
                                        );
                                        started_web = true;
                                    }
                                }
                                if eager_tabs {
                                    let all_tabs: Vec<(TabId, String)> = app_state
                                        .borrow()
                                        .tabs
                                        .tabs
                                        .iter()
                                        .filter(|t| is_web_url(&t.url))
                                        .map(|t| (t.id, t.url.clone()))
                                        .collect();
                                    for (tid, u) in all_tabs {
                                        if content_views.borrow().contains_key(&tid) {
                                            continue;
                                        }
                                        ensure_content_tab(
                                            tid,
                                            &u,
                                            &window,
                                            &web_context_ref,
                                            &content_views,
                                            &proxy,
                                            &app_state,
                                        );
                                    }
                                }
                                if !started_web {
                                    let _ = proxy.send_event(AppEvent::ReadyPing);
                                }
                            }
                            ShellCmd::WinClose => {
                                {
                                    let mut st = app_state.borrow_mut();
                                    if st.config.limpar_downloads_ao_fechar {
                                        st.store.downloads.clear();
                                    }
                                }
                                persist_all(&app_state.borrow(), &profile);
                                shutdown_all(&shell_opt, &content_views, &profile, app_state.borrow().private_mode);
                                *control_flow = ControlFlow::Exit;
                            }
                            ShellCmd::WinMin => unsafe {
                                let _ = ShowWindow(hwnd, SW_MINIMIZE);
                            },
                            ShellCmd::WinMax => {
                                window.set_maximized(!window.is_maximized());
                            }
                            ShellCmd::WinDrag => unsafe {
                                let _ = ReleaseCapture();
                                SendMessageW(hwnd, WM_NCLBUTTONDOWN, Some(windows::Win32::Foundation::WPARAM(HTCAPTION as usize)), Some(windows::Win32::Foundation::LPARAM(0)));
                            },
                            ShellCmd::Layout { bar_h, sidebar_w, content_visible, .. } => {
                                {
                                    let mut st = app_state.borrow_mut();
                                    st.layout.bar_h_logical = bar_h;
                                    st.layout.sidebar_w_logical = sidebar_w;
                                    st.layout.content_visible = content_visible;
                                }
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::Back => {
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        unsafe {
                                            if let Ok(core) = wv.controller().CoreWebView2() {
                                                let _ = core.GoBack();
                                            }
                                        }
                                    }
                                }
                            }
                            ShellCmd::Forward => {
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        unsafe {
                                            if let Ok(core) = wv.controller().CoreWebView2() {
                                                let _ = core.GoForward();
                                            }
                                        }
                                    }
                                }
                            }
                            ShellCmd::Reload => {
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    {
                                        let mut st = app_state.borrow_mut();
                                        if let Some(t) = st.tabs.get_mut(aid) {
                                            t.blocked_count = 0;
                                        }
                                        st.tab_errors.remove(&aid);
                                        st.error_state = None;
                                    }
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        let _ = wv.reload();
                                    }
                                    push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                }
                            }
                            ShellCmd::Stop => {
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        unsafe {
                                            if let Ok(core) = wv.controller().CoreWebView2() {
                                                let _ = core.Stop();
                                            }
                                        }
                                    }
                                }
                            }
                            ShellCmd::Navigate { text } => {
                                let se = app_state.borrow().config.motor_busca.clone();
                                match classify_address_input(&text, &se) {
                                    AddressAction::Empty => {}
                                    AddressAction::Internal(aero_url) => {
                                        let aid = app_state.borrow().tabs.active_id;
                                        if let Some(id) = aid {
                                            {
                                                let mut st = app_state.borrow_mut();
                                                if let Some(t) = st.tabs.get_mut(id) {
                                                    t.url = aero_url;
                                                    t.title = "Nova aba".into();
                                                    t.is_loading = false;
                                                }
                                                st.tab_errors.remove(&id);
                                                st.error_state = None;
                                            }
                                            hide_all_content(&content_views);
                                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, true);
                                        }
                                    }
                                    AddressAction::Navigate(url) | AddressAction::Search { url, .. } => {
                                        let aid = app_state.borrow().tabs.active_id;
                                        if let Some(id) = aid {
                                            {
                                                let mut st = app_state.borrow_mut();
                                                if let Some(t) = st.tabs.get_mut(id) {
                                                    t.url = url.clone();
                                                    t.is_loading = true;
                                                    t.blocked_count = 0;
                                                }
                                                st.tab_errors.remove(&id);
                                                if st.tabs.active_id == Some(id) {
                                                    st.error_state = None;
                                                }
                                            }
                                            ensure_content_tab(id, &url, &window, &web_context_ref, &content_views, &proxy, &app_state);
                                            app_state.borrow_mut().layout.content_visible = true;
                                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, true);
                                            apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                                        }
                                    }
                                    AddressAction::ConfirmExternal(ext) => {
                                        let _ = proxy.send_event(AppEvent::ExternalProtocol { tab_id: None, uri: ext });
                                    }
                                }
                            }
                            ShellCmd::NewTab => {
                                let new_url = if app_state.borrow().config.nova_aba_abre == "vazia" {
                                    "about:blank".to_string()
                                } else {
                                    "aero://nova-aba".to_string()
                                };
                                let new_id = {
                                    let mut st = app_state.borrow_mut();
                                    let id = st.tabs.open_tab(new_url, true);
                                    if let Some(t) = st.tabs.get_mut(id) {
                                        t.last_active_ms = now_ms();
                                    }
                                    st.last_active.insert(id, Instant::now());
                                    st.tab_errors.remove(&id);
                                    st.error_state = None;
                                    id
                                };
                                let _ = new_id;
                                hide_all_content(&content_views);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, true);
                                eval_shell(&shell_opt, &json!({"type": "focus_address"}));
                            }
                            ShellCmd::NewPrivateWindow => {
                                if let Ok(exe) = std::env::current_exe() {
                                    let _ = std::process::Command::new(exe).arg("--private").spawn();
                                }
                            }
                            ShellCmd::NewWindow => {
                                // Janela independente em processo próprio (mesmo perfil quando não é privada).
                                if let Ok(exe) = std::env::current_exe() {
                                    let mut cmd = std::process::Command::new(exe);
                                    if app_state.borrow().private_mode {
                                        cmd.arg("--private").arg("--new-window");
                                    } else {
                                        cmd.arg("--new-window")
                                            .arg("--user-data-dir")
                                            .arg(&profile.root_dir);
                                    }
                                    let _ = cmd.spawn();
                                }
                            }
                            ShellCmd::CloseTab { id } => {
                                let tid = TabId(id);
                                let pend_ids: Vec<u64> = app_state
                                    .borrow()
                                    .pending_perms
                                    .borrow()
                                    .iter()
                                    .filter(|(_, p)| p.tab_id == tid)
                                    .map(|(k, _)| *k)
                                    .collect();
                                for pid in pend_ids {
                                    answer_permission(&app_state, pid, false);
                                }
                                {
                                    let mut st = app_state.borrow_mut();
                                    st.cert_pending.remove(&tid);
                                    st.tab_errors.remove(&tid);
                                }
                                if let Some(wv) = content_views.borrow_mut().remove(&tid) {
                                    unsafe { let _ = wv.controller().Close(); }
                                    drop(wv);
                                }
                                let empty = {
                                    let mut st = app_state.borrow_mut();
                                    st.tabs.close_tab(tid);
                                    if st.pending_login.as_ref().map(|(t, _, _, _)| *t) == Some(tid) {
                                        st.pending_login = None;
                                    }
                                    st.tabs.tabs.is_empty()
                                };
                                if empty {
                                    app_state.borrow_mut().tabs.open_tab("aero://nova-aba", true);
                                }
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::ActivateTab { id } => {
                                let tid = TabId(id);
                                let (tab_url, was_suspended) = {
                                    let mut st = app_state.borrow_mut();
                                    let prev_state = st.tabs.get(tid).map(|t| t.state);
                                    st.tabs.activate(tid);
                                    st.last_active.insert(tid, Instant::now());
                                    if let Some(t) = st.tabs.get_mut(tid) {
                                        t.last_active_ms = now_ms();
                                    }
                                    st.error_state = st.tab_errors.get(&tid).cloned();
                                    (
                                        st.tabs.get(tid).map(|t| t.url.clone()),
                                        prev_state == Some(TabState::Suspended),
                                    )
                                };
                                if was_suspended {
                                    if let Some(wv) = content_views.borrow().get(&tid) {
                                        resume_tab(wv);
                                    }
                                }
                                if let Some(u) = tab_url {
                                    if is_web_url(&u) {
                                        ensure_content_tab(tid, &u, &window, &web_context_ref, &content_views, &proxy, &app_state);
                                    }
                                }
                                // Garante que abas adormecidas fiquem ocultas e a ativa apareça.
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::ReorderTab { id, to_index } => {
                                app_state.borrow_mut().tabs.reorder(TabId(id), to_index);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::ReopenClosed => {
                                let new_id = app_state.borrow_mut().tabs.reopen_closed();
                                if let Some(tid) = new_id {
                                    if let Some(u) = app_state.borrow().tabs.get(tid).map(|t| t.url.clone()) {
                                        if !u.is_empty() && !u.starts_with("aero://") {
                                            ensure_content_tab(tid, &u, &window, &web_context_ref, &content_views, &proxy, &app_state);
                                        }
                                    }
                                }
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::Suggest { query } => {
                                let items: Vec<ShellSuggestion> = app_state
                                    .borrow()
                                    .store
                                    .suggest_local(&query, 6)
                                    .into_iter()
                                    .map(|(kind, title, url)| ShellSuggestion { kind, title, url })
                                    .collect();
                                eval_shell(&shell_opt, &json!({ "type": "suggestions", "items": items }));
                            }
                            ShellCmd::AddBookmark { title, url } => {
                                app_state.borrow_mut().store.add_bookmark(&title, &url, "Favoritos");
                                persist_store(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message":"Salvo nos Favoritos"}));
                            }
                            ShellCmd::RemoveBookmark { id } => {
                                app_state.borrow_mut().store.remove_bookmark(id);
                                persist_store(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::ToggleReading { title, url } => {
                                let added = app_state.borrow_mut().store.toggle_reading_list(&title, &url, &local_timestamp());
                                persist_store(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message": if added { "Salvo na Lista de Leitura" } else { "Removido da Lista de Leitura" }}));
                            }
                            ShellCmd::ClearHistory => {
                                app_state.borrow_mut().store.history.clear();
                                persist_store(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message":"Histórico local apagado"}));
                            }
                            ShellCmd::CreateGroup { nome } => {
                                let colors = ["#007AFF", "#5856D6", "#0F766E", "#FF9500", "#FF3B30"];
                                let idx = app_state.borrow().tabs.groups.len();
                                app_state.borrow_mut().tabs.create_group(nome, colors[idx % colors.len()]);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::DeleteGroup { id } => {
                                app_state.borrow_mut().tabs.delete_group(id);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::SwitchGroup { id } => {
                                app_state.borrow_mut().tabs.active_group_id = id;
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::ToggleSiteBlocker { domain } => {
                                let enabled = app_state.borrow_mut().config.toggle_blocker_for(&domain);
                                persist_config(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message": if enabled { "Bloqueio religado neste site" } else { "Bloqueio pausado neste site" }}));
                            }
                            ShellCmd::UpdateConfig { patch } => {
                                let (dark_now, mica_now) = {
                                    let mut st = app_state.borrow_mut();
                                    if let Ok(mut cur) = serde_json::to_value(&st.config) {
                                        if let (Some(dst), Some(src)) = (cur.as_object_mut(), patch.as_object()) {
                                            for (k, v) in src {
                                                dst.insert(k.clone(), v.clone());
                                            }
                                        }
                                        if let Ok(next_cfg) = serde_json::from_value::<AeroConfig>(cur) {
                                            st.config = next_cfg;
                                        }
                                    }
                                    if !st.private_mode {
                                        let _ = st.config.save(&profile.config_file);
                                    }
                                    let d = if st.private_mode { true } else { resolve_is_dark(st.config.tema) };
                                    st.last_dark = Some(d);
                                    (d, st.config.efeito_translucido)
                                };
                                apply_theme_to_views(hwnd, dark_now, mica_now, &shell_opt, &content_views);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::RequestSnapshot { target_overlay } => {
                                let aid = app_state.borrow().tabs.active_id;
                                if let Some(id) = aid {
                                    if let Some(wv) = content_views.borrow().get(&id) {
                                        capture_preview_async(wv, target_overlay, proxy.clone());
                                        return;
                                    }
                                }
                                let _ = proxy.send_event(AppEvent::SnapshotReady {
                                    target_overlay,
                                    data_url: String::new(),
                                });
                            }
                            ShellCmd::Find { query, forward } => {
                                let text = {
                                    let mut st = app_state.borrow_mut();
                                    if query.is_empty() {
                                        st.find_query.clear();
                                        st.find_total = 0;
                                        st.find_current = 0;
                                    } else if st.find_query != query {
                                        st.find_query = query.clone();
                                        st.find_total = 0;
                                        st.find_current = 1;
                                    } else if forward {
                                        let next = st.find_current + 1;
                                        st.find_current = if st.find_total > 0 && next > st.find_total {
                                            1
                                        } else {
                                            next
                                        };
                                    } else {
                                        st.find_current = if st.find_current > 1 {
                                            st.find_current - 1
                                        } else if st.find_total > 0 {
                                            st.find_total
                                        } else {
                                            1
                                        };
                                    }
                                    format!("{}/{}", st.find_current, st.find_total)
                                };
                                eval_shell(&shell_opt, &json!({"type": "find_count", "text": text}));
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        let escaped = serde_json::to_string(&query).unwrap_or_else(|_| "\"\"".into());
                                        let back = if forward { "false" } else { "true" };
                                        let _ = wv.evaluate_script(&format!(
                                            "(function(){{ var q={escaped}; try{{ if(q) window.find(q, false, {back}, true, false, false, false); }}catch(e){{}} if(q){{ var t=(document.body&&document.body.innerText||'').toLowerCase(); var ql=q.toLowerCase(); var n=0; var i=0; while((i=t.indexOf(ql,i))!==-1){{ n++; i+=ql.length; }} try{{ window.chrome.webview.postMessage(JSON.stringify({{type:'find_count', total:n}})); }}catch(e){{}} }} else {{ window.getSelection()?.removeAllRanges(); try{{ window.chrome.webview.postMessage(JSON.stringify({{type:'find_count', total:0}})); }}catch(e){{}} }} }})();"
                                        ));
                                    }
                                }
                            }
                            ShellCmd::FindClear => {
                                {
                                    let mut st = app_state.borrow_mut();
                                    st.find_query.clear();
                                    st.find_total = 0;
                                    st.find_current = 0;
                                }
                                eval_shell(&shell_opt, &json!({"type": "find_count", "text": "0/0"}));
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        let _ = wv.evaluate_script("window.getSelection()?.removeAllRanges();");
                                    }
                                }
                            }
                            ShellCmd::Zoom { delta } => {
                                if let Some(aid) = app_state.borrow().tabs.active_id {
                                    let (new_zoom, host) = {
                                        let mut st = app_state.borrow_mut();
                                        let mut z = 100u32;
                                        if let Some(t) = st.tabs.get_mut(aid) {
                                            z = if delta == 0 { 100 } else { (t.zoom_pct as i32 + delta).clamp(50, 250) as u32 };
                                            t.zoom_pct = z;
                                        }
                                        let host = st.tabs.get(aid).and_then(|t| site_host(&t.url));
                                        if !st.private_mode {
                                            if let Some(h) = host.as_deref() {
                                                st.store.set_site_zoom(h, z);
                                            }
                                        }
                                        (z, host)
                                    };
                                    persist_store(&app_state.borrow(), &profile);
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        let _ = wv.zoom(new_zoom as f64 / 100.0);
                                    }
                                    let msg = match host {
                                        Some(h) => format!("Zoom: {new_zoom}% (salvo para {h})"),
                                        None => format!("Zoom: {new_zoom}%"),
                                    };
                                    eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                }
                            }
                            ShellCmd::UpdateBookmark { id, title, url } => {
                                {
                                    let mut st = app_state.borrow_mut();
                                    if let Some(b) = st.store.bookmarks.iter_mut().find(|b| b.id == id) {
                                        if !title.trim().is_empty() {
                                            b.title = title.trim().to_string();
                                        }
                                        if !url.trim().is_empty() {
                                            b.url = url.trim().to_string();
                                        }
                                    }
                                }
                                persist_store(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message":"Favorito atualizado"}));
                            }
                            ShellCmd::DuplicateTab { id } => {
                                let new_id = {
                                    let mut st = app_state.borrow_mut();
                                    let nid = st.tabs.duplicate_tab(TabId(id));
                                    if let Some(nid2) = nid {
                                        st.last_active.insert(nid2, Instant::now());
                                    }
                                    nid
                                };
                                if let Some(nid) = new_id {
                                    let url = app_state.borrow().tabs.get(nid).map(|t| t.url.clone()).unwrap_or_default();
                                    if is_web_url(&url) {
                                        ensure_content_tab(nid, &url, &window, &web_context_ref, &content_views, &proxy, &app_state);
                                    }
                                }
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::TogglePin { id } => {
                                app_state.borrow_mut().tabs.toggle_pin(TabId(id));
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::OpenDownload { path, reveal } => {
                                if std::path::Path::new(&path).exists() {
                                    if reveal {
                                        let _ = std::process::Command::new("explorer.exe")
                                            .arg(format!("/select,{}", path))
                                            .spawn();
                                    } else {
                                        let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
                                        unsafe {
                                            let _ = windows::Win32::UI::Shell::ShellExecuteW(
                                                None,
                                                w!("open"),
                                                windows::core::PCWSTR(wide.as_ptr()),
                                                None,
                                                None,
                                                windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL,
                                            );
                                        }
                                    }
                                } else {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Arquivo não encontrado no computador"}));
                                }
                            }
                            ShellCmd::ClearSiteData { domain } => {
                                let aid = app_state.borrow().tabs.active_id;
                                if let Some(id) = aid {
                                    if let Some(wv) = content_views.borrow().get(&id) {
                                        clear_site_data(wv, &domain);
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Dados locais deste site apagados"}));
                                    }
                                }
                            }
                            ShellCmd::ChooseWallpaper => {
                                if app_state.borrow().private_mode {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Imagem própria não é salva em janela privada"}));
                                    return;
                                }
                                let Some(src) = pick_wallpaper_file(hwnd) else {
                                    return;
                                };
                                let ext = src
                                    .extension()
                                    .and_then(|e| e.to_str())
                                    .unwrap_or("")
                                    .to_ascii_lowercase();
                                if !["png", "jpg", "jpeg", "webp", "bmp", "gif"].contains(&ext.as_str()) {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Formato não suportado. Use PNG, JPG, WEBP, BMP ou GIF."}));
                                    return;
                                }
                                let size = std::fs::metadata(&src).map(|m| m.len()).unwrap_or(u64::MAX);
                                if size > 12 * 1024 * 1024 {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Imagem muito grande (máximo 12 MB)"}));
                                    return;
                                }
                                let Ok(bytes) = std::fs::read(&src) else {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Não foi possível ler a imagem escolhida"}));
                                    return;
                                };
                                let dir = profile.root_dir.join("wallpaper");
                                let _ = std::fs::create_dir_all(&dir);
                                if let Ok(entries) = std::fs::read_dir(&dir) {
                                    for e in entries.flatten() {
                                        let n = e.file_name().to_string_lossy().to_string();
                                        if n.starts_with("parede.") && n != format!("parede.{ext}") {
                                            let _ = std::fs::remove_file(e.path());
                                        }
                                    }
                                }
                                let fname = format!("parede.{ext}");
                                if std::fs::write(dir.join(&fname), &bytes).is_err() {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Não foi possível salvar a imagem no perfil"}));
                                    return;
                                }
                                {
                                    let mut st = app_state.borrow_mut();
                                    st.config.papel_parede_nova_aba = format!("custom:{fname}:{}", now_ms());
                                    if !st.private_mode {
                                        let _ = st.config.save(&profile.config_file);
                                    }
                                }
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message":"Papel de parede próprio aplicado"}));
                            }
                            ShellCmd::ImportFavorites => {
                                if app_state.borrow().private_mode {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Importação de favoritos indisponível em janela privada"}));
                                    return;
                                }
                                let Some(path) = pick_bookmarks_file(hwnd) else {
                                    return;
                                };
                                match std::fs::metadata(&path) {
                                    Ok(m) if m.len() > 16 * 1024 * 1024 => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Arquivo de favoritos muito grande (máximo 16 MB)"}));
                                    }
                                    Ok(_) => match std::fs::read(&path) {
                                        Ok(bytes) => {
                                            let content = String::from_utf8_lossy(&bytes);
                                            let name = path
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_default();
                                            let items = import::parse_bookmarks_file(&name, &content);
                                            let summary = app_state.borrow_mut().store.import_bookmarks(&items);
                                            persist_store(&app_state.borrow(), &profile);
                                            push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                            let msg = if summary.added == 0 && summary.duplicates == 0 {
                                                format!("Nenhum favorito importado ({} endereços inválidos)", summary.invalid)
                                            } else {
                                                format!(
                                                    "{} favoritos importados · {} duplicados ignorados · {} inválidos",
                                                    summary.added, summary.duplicates, summary.invalid
                                                )
                                            };
                                            eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                        }
                                        Err(_) => {
                                            eval_shell(&shell_opt, &json!({"type":"toast","message":"Não foi possível ler o arquivo de favoritos"}));
                                        }
                                    },
                                    Err(_) => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Arquivo de favoritos não encontrado"}));
                                    }
                                }
                            }
                            ShellCmd::ChooseDownloadFolder => {
                                if app_state.borrow().private_mode {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Configuração de pasta indisponível em janela privada"}));
                                    return;
                                }
                                let Some(dir) = pick_folder(hwnd) else {
                                    return;
                                };
                                let s = dir.to_string_lossy().to_string();
                                {
                                    let mut st = app_state.borrow_mut();
                                    st.config.pasta_downloads = s.clone();
                                    let _ = st.config.save(&profile.config_file);
                                }
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message": format!("Pasta de downloads: {s}")}));
                            }
                            ShellCmd::DownloadAction { id, action } => {
                                let mut changed = false;
                                {
                                    let mut st = app_state.borrow_mut();
                                    let op = st
                                        .download_by_item
                                        .get(&id)
                                        .and_then(|k| st.download_ops.borrow().get(k).cloned());
                                    let Some(op) = op else {
                                        return;
                                    };
                                    match action.as_str() {
                                        "pausar" => {
                                            if unsafe { op.Pause() }.is_ok() {
                                                if let Some(d) = st.store.downloads.iter_mut().find(|d| d.id == id) {
                                                    d.state = "pausado".into();
                                                }
                                                changed = true;
                                            }
                                        }
                                        "retomar" => {
                                            if unsafe { op.Resume() }.is_ok() {
                                                if let Some(d) = st.store.downloads.iter_mut().find(|d| d.id == id) {
                                                    d.state = "em-andamento".into();
                                                }
                                                changed = true;
                                            }
                                        }
                                        "cancelar" => {
                                            let _ = unsafe { op.Cancel() };
                                            if let Some(d) = st.store.downloads.iter_mut().find(|d| d.id == id) {
                                                d.state = "cancelado".into();
                                            }
                                            changed = true;
                                        }
                                        _ => {}
                                    }
                                }
                                if changed {
                                    persist_store(&app_state.borrow(), &profile);
                                    push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                }
                            }
                            ShellCmd::VaultAdd { domain, usuario, senha } => {
                                let result: std::result::Result<String, &'static str> = (|| {
                                    let st = app_state.borrow();
                                    if st.private_mode {
                                        return Err("O cofre de senhas não é usado em janela privada");
                                    }
                                    let Some(db) = &st.db else {
                                        return Err("Cofre local indisponível neste perfil");
                                    };
                                    let raw = domain.trim();
                                    let dom = if raw.contains("://") {
                                        site_host(raw).map(|h| normalize_host(&h)).unwrap_or_default()
                                    } else {
                                        normalize_host(raw)
                                    };
                                    let user = usuario.trim().to_string();
                                    if dom.is_empty() || dom.len() > 255 || dom.contains('/') || dom.contains(' ') {
                                        return Err("Informe um domínio válido (ex.: exemplo.com.br)");
                                    }
                                    if user.len() > 512 || senha.is_empty() || senha.len() > 2048 {
                                        return Err("Informe usuário (até 512) e senha (até 2048)");
                                    }
                                    let payload = aero_core::VaultPayload::new(&user, &senha);
                                    let blob = crate::vault::encrypt_payload(&payload)
                                        .map_err(|_| "Não foi possível criptografar a senha com Windows DPAPI")?;
                                    let existing = db
                                        .vault_find_by_domain(&dom)
                                        .map_err(|_| "Falha ao consultar o cofre local")?;
                                    let mut updated = false;
                                    for rec in existing {
                                        if let Ok(pl) = crate::vault::decrypt_payload(&rec.blob) {
                                            if pl.usuario == user {
                                                db.vault_update_blob(rec.id, &blob)
                                                    .map_err(|_| "Falha ao atualizar a senha no cofre local")?;
                                                updated = true;
                                                break;
                                            }
                                        }
                                    }
                                    if !updated {
                                        db.vault_insert(&dom, &blob, &local_timestamp())
                                            .map_err(|_| "Falha ao salvar a senha no cofre local")?;
                                    }
                                    Ok(format!(
                                        "Senha de {user} em {dom} {} com proteção do Windows (DPAPI)",
                                        if updated { "atualizada" } else { "salva" }
                                    ))
                                })();
                                match result {
                                    Ok(msg) => {
                                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                        eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                    }
                                    Err(msg) => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                    }
                                }
                            }
                            ShellCmd::VaultReveal { id } => {
                                let blob = app_state
                                    .borrow()
                                    .db
                                    .as_ref()
                                    .and_then(|db| db.vault_get(id).ok().flatten())
                                    .map(|r| r.blob);
                                let Some(blob) = blob else {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Senha não encontrada no cofre local"}));
                                    return;
                                };
                                match crate::vault::confirmar_identidade(
                                    hwnd,
                                    "Confirme sua identidade para mostrar a senha salva no Aero",
                                ) {
                                    Ok(true) => match crate::vault::decrypt_payload(&blob) {
                                        Ok(pay) => {
                                            eval_shell(
                                                &shell_opt,
                                                &json!({"type":"vault_reveal", "id": id, "senha": pay.senha}),
                                            );
                                        }
                                        Err(_) => {
                                            eval_shell(&shell_opt, &json!({"type":"toast","message":"Não foi possível abrir esta senha (blob DPAPI inválido para este usuário do Windows)"}));
                                        }
                                    },
                                    Ok(false) => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Confirmação cancelada — senha não revelada"}));
                                    }
                                    Err(e) => {
                                        tracing::warn!(error = %e, "confirmacao de identidade indisponivel");
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Confirmação do Windows indisponível — senha não revelada"}));
                                    }
                                }
                            }
                            ShellCmd::VaultCopy { id } => {
                                let blob = app_state
                                    .borrow()
                                    .db
                                    .as_ref()
                                    .and_then(|db| db.vault_get(id).ok().flatten())
                                    .map(|r| r.blob);
                                let Some(blob) = blob else {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Senha não encontrada no cofre local"}));
                                    return;
                                };
                                match crate::vault::confirmar_identidade(
                                    hwnd,
                                    "Confirme sua identidade para copiar a senha salva no Aero",
                                ) {
                                    Ok(true) => match crate::vault::decrypt_payload(&blob)
                                        .and_then(|pay| crate::vault::copiar_para_area_transferencia(hwnd, &pay.senha))
                                    {
                                        Ok(()) => {
                                            eval_shell(&shell_opt, &json!({"type":"toast","message":"Senha copiada para a área de transferência"}));
                                        }
                                        Err(_) => {
                                            eval_shell(&shell_opt, &json!({"type":"toast","message":"Não foi possível copiar a senha"}));
                                        }
                                    },
                                    Ok(false) => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Confirmação cancelada — senha não copiada"}));
                                    }
                                    Err(e) => {
                                        tracing::warn!(error = %e, "confirmacao de identidade indisponivel");
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Confirmação do Windows indisponível — senha não copiada"}));
                                    }
                                }
                            }
                            ShellCmd::VaultDelete { id } => {
                                let ok = app_state
                                    .borrow()
                                    .db
                                    .as_ref()
                                    .map(|db| db.vault_delete(id).is_ok())
                                    .unwrap_or(false);
                                if ok {
                                    push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Senha removida do cofre local"}));
                                } else {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"Não foi possível remover a senha"}));
                                }
                            }
                            ShellCmd::CheckUpdates => {
                                if app_state.borrow().update_busy {
                                    return;
                                }
                                app_state.borrow_mut().update_busy = true;
                                eval_shell(&shell_opt, &json!({"type":"toast","message":"Procurando atualizações no GitHub…"}));
                                start_update_check(&proxy, true, Duration::ZERO);
                            }
                            ShellCmd::DownloadUpdate => {
                                let rel = app_state.borrow().update_release.clone();
                                let Some(rel) = rel else { return; };
                                if app_state.borrow().update_busy {
                                    return;
                                }
                                app_state.borrow_mut().update_busy = true;
                                eval_shell(&shell_opt, &json!({"type":"toast","message": format!("Baixando o Aero {} e conferindo o SHA-256…", rel.versao)}));
                                let p = proxy.clone();
                                std::thread::spawn(move || {
                                    let result = crate::update_github::baixar_instalador(&rel.instalador, &rel.somas).map(|caminho| {
                                        let hash = std::fs::read(&caminho).map(|b| aero_core::update::sha256_hex(&b)).unwrap_or_default();
                                        (caminho, hash)
                                    });
                                    let _ = p.send_event(AppEvent::UpdateDownloaded { result });
                                });
                            }
                            ShellCmd::OpenReleasePage => {
                                let url = app_state
                                    .borrow()
                                    .update_release
                                    .as_ref()
                                    .map(|r| r.pagina.clone())
                                    .unwrap_or_else(|| aero_core::update::PAGINA_RELEASES.to_string());
                                let _ = proxy.send_event(AppEvent::OpenUrl { url });
                            }
                            ShellCmd::InstallUpdate => {
                                let ready = app_state.borrow_mut().update_ready.take();
                                let Some((caminho, hash)) = ready else { return; };
                                // Reconfere o arquivo imediatamente antes de executar.
                                if hash.len() != 64 || !crate::update_github::reconferir(&caminho, &hash) {
                                    let _ = std::fs::remove_file(&caminho);
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"O instalador baixado mudou desde a conferência. Foi apagado e nada foi instalado."}));
                                    return;
                                }
                                let params = windows::core::HSTRING::from("/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /ABRIRAERO");
                                let arquivo = windows::core::HSTRING::from(caminho.as_os_str());
                                let r = unsafe { ShellExecuteW(Some(hwnd), w!("open"), &arquivo, &params, PCWSTR::null(), SW_SHOWNORMAL) };
                                if (r.0 as isize) <= 32 {
                                    eval_shell(&shell_opt, &json!({"type":"toast","message":"O Windows não abriu o instalador. A versão atual continua instalada."}));
                                    return;
                                }
                                tracing::info!("instalador da atualização iniciado; fechando o Aero");
                                {
                                    let mut st = app_state.borrow_mut();
                                    if st.config.limpar_downloads_ao_fechar {
                                        st.store.downloads.clear();
                                    }
                                }
                                persist_all(&app_state.borrow(), &profile);
                                shutdown_all(&shell_opt, &content_views, &profile, app_state.borrow().private_mode);
                                *control_flow = ControlFlow::Exit;
                            }
                            ShellCmd::UpdateFromFile => {
                                let Some(path) = crate::update_apply::escolher_pacote(hwnd) else {
                                    return;
                                };
                                match crate::update_apply::preparar(&path) {
                                    Ok((_, pacote)) => {
                                        let nome = path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default();
                                        app_state.borrow_mut().pending_update = Some(path);
                                        eval_shell(
                                            &shell_opt,
                                            &json!({
                                                "type": "command",
                                                "command": "confirm_update",
                                                "arquivo": nome,
                                                "sha256": pacote.sha256_hex,
                                                "tamanho": pacote.tamanho,
                                                "assinado": pacote.assinado,
                                            }),
                                        );
                                    }
                                    Err(msg) => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                    }
                                }
                            }
                            ShellCmd::ConfirmUpdate { accept } => {
                                let pending = app_state.borrow_mut().pending_update.take();
                                if let (Some(path), true) = (pending, accept) {
                                    let msg = match std::env::current_exe() {
                                        Ok(alvo) => match crate::update_apply::instalar(&path, &alvo) {
                                            Ok(_) => "Atualização instalada. Feche e abra o Aero para usar a nova versão.".to_string(),
                                            Err(e) => e,
                                        },
                                        Err(_) => "Não foi possível localizar o executável do Aero.".to_string(),
                                    };
                                    eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                }
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::CertProceed => {
                                let target = {
                                    let mut st = app_state.borrow_mut();
                                    let aid = st.tabs.active_id;
                                    let err = aid.and_then(|a| st.tab_errors.get(&a).cloned());
                                    match (aid, err) {
                                        (Some(a), Some(e)) if e.kind == "certificado" && e.can_proceed && !e.host.is_empty() => {
                                            st.cert_bypass.insert(e.host.clone());
                                            st.tab_errors.remove(&a);
                                            st.error_state = None;
                                            if let Some(t) = st.tabs.get_mut(a) {
                                                t.is_loading = true;
                                            }
                                            Some((a, e.url, e.host))
                                        }
                                        _ => None,
                                    }
                                };
                                if let Some((aid, url, host)) = target {
                                    tracing::warn!(host = %host, "usuário escolheu continuar com certificado inválido (só nesta sessão)");
                                    if let Some(wv) = content_views.borrow().get(&aid) {
                                        let _ = wv.load_url(&url);
                                    }
                                    push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                    apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                                    eval_shell(&shell_opt, &json!({"type":"toast","message": format!("Conexão insegura com {host} liberada só até fechar o Aero. Senhas não serão preenchidas.")}));
                                }
                            }
                            ShellCmd::CertGoBack => {
                                let aid = app_state.borrow().tabs.active_id;
                                if let Some(aid) = aid {
                                    let went_back = {
                                        let views = content_views.borrow();
                                        let mut ok = false;
                                        if let Some(wv) = views.get(&aid) {
                                            unsafe {
                                                if let Ok(core) = wv.controller().CoreWebView2() {
                                                    let mut can = windows::core::BOOL(0);
                                                    let _ = core.CanGoBack(&mut can);
                                                    if can.as_bool() {
                                                        ok = core.GoBack().is_ok();
                                                    }
                                                }
                                            }
                                        }
                                        ok
                                    };
                                    {
                                        let mut st = app_state.borrow_mut();
                                        st.tab_errors.remove(&aid);
                                        st.error_state = None;
                                        if !went_back {
                                            if let Some(t) = st.tabs.get_mut(aid) {
                                                t.url = "aero://nova-aba".into();
                                                t.title = "Nova aba".into();
                                                t.is_loading = false;
                                            }
                                        }
                                    }
                                    if !went_back {
                                        hide_all_content(&content_views);
                                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, true);
                                    } else {
                                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                        apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                                    }
                                }
                            }
                            ShellCmd::PermissionAnswer { id, allow, remember } => {
                                if let Some((host, tipo)) = answer_permission(&app_state, id, allow) {
                                    let lembravel = aero_core::security::PERMISSOES_PERSISTIDAS.contains(&tipo.as_str());
                                    if remember && lembravel {
                                        app_state.borrow_mut().store.set_site_permission(
                                            &host,
                                            &tipo,
                                            if allow { "permitir" } else { "bloquear" },
                                        );
                                        persist_store(&app_state.borrow(), &profile);
                                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                    }
                                }
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::ExternalAnswer { id, accept } => {
                                let uri = app_state.borrow_mut().pending_external.remove(&id);
                                if let (Some(uri), true) = (uri, accept) {
                                    // Revalida antes de abrir: nunca confia só na casca.
                                    if let ProtocoloExterno::PedirConfirmacao { uri, .. } = classificar_protocolo_externo(&uri) {
                                        let h = windows::core::HSTRING::from(uri.as_str());
                                        let r = unsafe { ShellExecuteW(Some(hwnd), w!("open"), &h, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
                                        let ok = r.0 as isize > 32;
                                        eval_shell(&shell_opt, &json!({"type":"toast","message": if ok { "Abrindo no aplicativo externo" } else { "Nenhum aplicativo do Windows abriu este endereço" }}));
                                    }
                                }
                                apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                            }
                            ShellCmd::SetSitePermission { domain, kind, value } => {
                                let ok = app_state.borrow_mut().store.set_site_permission(&domain, &kind, &value);
                                if ok {
                                    persist_store(&app_state.borrow(), &profile);
                                }
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                            }
                            ShellCmd::RemoveSitePermission { domain } => {
                                app_state.borrow_mut().store.remove_site_permission(&domain);
                                persist_store(&app_state.borrow(), &profile);
                                push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                eval_shell(&shell_opt, &json!({"type":"toast","message": "Permissões e zoom do site redefinidos"}));
                            }
ShellCmd::ConfirmSavePassword { accept } => {
                                let pending = app_state.borrow_mut().pending_login.take();
                                let Some((_, dom, user, pass)) = pending else {
                                    return;
                                };
                                if !accept {
                                    return;
                                }
                                let result: std::result::Result<(), &'static str> = (|| {
                                    let st = app_state.borrow();
                                    if st.private_mode {
                                        return Err("Janela privada não salva senhas");
                                    }
                                    let Some(db) = &st.db else {
                                        return Err("Cofre local indisponível");
                                    };
                                    let payload = aero_core::VaultPayload::new(&user, &pass);
                                    let blob = crate::vault::encrypt_payload(&payload)
                                        .map_err(|_| "Falha ao criptografar a senha com Windows DPAPI")?;
                                    let existing = db
                                        .vault_find_by_domain(&dom)
                                        .map_err(|_| "Falha ao consultar o cofre local")?;
                                    let mut updated = false;
                                    for rec in existing {
                                        if let Ok(pl) = crate::vault::decrypt_payload(&rec.blob) {
                                            if pl.usuario == user {
                                                db.vault_update_blob(rec.id, &blob)
                                                    .map_err(|_| "Falha ao atualizar a senha no cofre local")?;
                                                updated = true;
                                                break;
                                            }
                                        }
                                    }
                                    if !updated {
                                        db.vault_insert(&dom, &blob, &local_timestamp())
                                            .map_err(|_| "Falha ao salvar a senha no cofre local")?;
                                    }
                                    Ok(())
                                })();
                                match result {
                                    Ok(()) => {
                                        push_state_to_shell(&shell_opt, &app_state.borrow(), None, false);
                                        eval_shell(&shell_opt, &json!({"type":"toast","message":"Senha salva no cofre local com proteção do Windows (DPAPI)"}));
                                    }
                                    Err(msg) => {
                                        eval_shell(&shell_opt, &json!({"type":"toast","message": msg}));
                                    }
                                }
                            }
                        }
                    }
                },
                Event::NewEvents(tao::event::StartCause::ResumeTimeReached { .. }) => {
                    if suspend_enabled {
                        suspend_idle_tabs(&app_state, &content_views, &proxy);
                    }
                }
                Event::WindowEvent { event: WindowEvent::Resized(_), .. }
                | Event::WindowEvent { event: WindowEvent::ScaleFactorChanged { .. }, .. } => {
                    apply_layout(&window, hwnd, &shell_opt, &content_views, &app_state.borrow());
                }
                Event::WindowEvent { event: WindowEvent::Focused(focused), .. } => {
                    app_state.borrow_mut().focused = focused;
                    eval_shell(&shell_opt, &json!({"type": "window_focus", "focused": focused}));
                    // Rede de segurança do tema ao vivo: confere o Windows ao ganhar foco.
                    if focused {
                        sync_system_theme(hwnd, &app_state, &shell_opt, &content_views);
                    }
                }
                Event::WindowEvent { event: WindowEvent::ThemeChanged(_), .. } => {
                    // Windows trocou claro/escuro com o Aero aberto (tema "Sistema").
                    sync_system_theme(hwnd, &app_state, &shell_opt, &content_views);
                }
                Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                    {
                        let mut st = app_state.borrow_mut();
                        if st.config.limpar_downloads_ao_fechar {
                            st.store.downloads.clear();
                        }
                    }
                    persist_all(&app_state.borrow(), &profile);
                    shutdown_all(&shell_opt, &content_views, &profile, app_state.borrow().private_mode);
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            }
        });
    }
}

fn ensure_content_tab(
    tab_id: TabId,
    url: &str,
    window: &Window,
    web_context: &Rc<RefCell<WebContext>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
    proxy: &EventLoopProxy<AppEvent>,
    app_state: &Rc<RefCell<AppState>>,
) {
    if let Some(existing) = content_views.borrow().get(&tab_id) {
        let current = existing.url().unwrap_or_default();
        if current != url {
            let _ = existing.load_url(url);
        }
        return;
    }

    let target = if url.starts_with("aero://") {
        internal_to_webview_url(url).unwrap_or_else(|| "about:blank".into())
    } else {
        url.to_string()
    };

    let p_load = proxy.clone();
    let p_nav = proxy.clone();
    let p_block = proxy.clone();
    let p_title = proxy.clone();
    let p_ipc = proxy.clone();
    let state_for_block = app_state.clone();
    let p_new_win = proxy.clone();
    let p_ext_nav = proxy.clone();
    let is_dark = if app_state.borrow().private_mode {
        true
    } else {
        resolve_is_dark(app_state.borrow().config.tema)
    };

    let built = {
        let mut ctx = web_context.borrow_mut();
        WebViewBuilder::new_with_web_context(&mut ctx)
            .with_url(&target)
            .with_visible(false)
            .with_initialization_script(CONTENT_SHORTCUTS_JS)
            .with_initialization_script(CONTENT_LOGIN_HOOK_JS)
            .with_document_title_changed_handler(move |title| {
                let _ = p_title.send_event(AppEvent::TabTitle { tab_id, title });
            })
            .with_ipc_handler(move |req| {
                let _ = p_ipc.send_event(AppEvent::ContentIpc {
                    tab_id,
                    body: req.body().to_string(),
                });
            })
            .with_new_window_req_handler(move |url, _features| {
                let _ = p_new_win.send_event(AppEvent::OpenUrl { url });
                NewWindowResponse::Deny
            })
            // Preenchimento geral do WebView2 desligado: senhas só no cofre DPAPI do Aero.
            .with_general_autofill_enabled(false)
            .with_navigation_handler(move |u| {
                if aero_core::is_external_scheme(&u) {
                    let _ = p_ext_nav.send_event(AppEvent::ExternalProtocol { tab_id: Some(tab_id), uri: u });
                    false
                } else {
                    true
                }
            })
            .build_as_child(window)
    };

    if let Ok(wv) = built {
        let _ = wv.set_theme(if is_dark { Theme::Dark } else { Theme::Light });
        // Páginas de erro em pt-BR (M1): usa NavigationCompleted direto para diferenciar
        // sucesso de falha (o handler de page-load do wry dispara Finished nos dois casos).
        unsafe {
            if let Ok(core) = wv.controller().CoreWebView2() {
                let handler = NavigationCompletedEventHandler::create(Box::new(
                    move |webview, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let mut ok = windows::core::BOOL(0);
                        let _ = args.IsSuccess(&mut ok);
                        let mut url = String::new();
                        if let Some(w) = webview {
                            let mut p = PWSTR(std::ptr::null_mut());
                            if w.Source(&mut p).is_ok() && !p.is_null() {
                                url = p.to_string().unwrap_or_default();
                            }
                        }
                        if ok.as_bool() {
                            let _ = p_load.send_event(AppEvent::TabLoaded { tab_id, url });
                        } else {
                            let mut code = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                            let _ = args.WebErrorStatus(&mut code);
                            let _ = p_nav.send_event(AppEvent::TabNavigateFailed {
                                tab_id,
                                url,
                                status: code.0,
                            });
                        }
                        Ok(())
                    },
                ));
                let mut token = 0i64;
                let _ = core.add_NavigationCompleted(&handler, &mut token);

                // Senhas nunca no gerenciador interno do WebView2 (só no cofre DPAPI do Aero).
                if let Ok(settings) = core.Settings() {
                    if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                        let _ = s4.SetIsPasswordAutosaveEnabled(false);
                        let _ = s4.SetIsGeneralAutofillEnabled(false);
                    }
                }

                // Certificado inválido (M4): cancela sempre, a menos que o usuário tenha
                // escolhido continuar neste host nesta sessão. Nunca ignora em silêncio.
                if let Ok(c14) = core.cast::<ICoreWebView2_14>() {
                    let st_cert = app_state.clone();
                    let p_cert = proxy.clone();
                    let cert_handler = ServerCertificateErrorDetectedEventHandler::create(Box::new(
                        move |_sender, args| {
                            let Some(args) = args else {
                                return Ok(());
                            };
                            let mut p = PWSTR(std::ptr::null_mut());
                            let uri = if args.RequestUri(&mut p).is_ok() { take_pwstr(p) } else { String::new() };
                            let mut status = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                            let _ = args.ErrorStatus(&mut status);
                            let host = site_host(&uri).unwrap_or_default();
                            let bypass = !host.is_empty()
                                && status.0 != 4
                                && st_cert
                                    .try_borrow()
                                    .map(|s| s.cert_bypass.contains(&host))
                                    .unwrap_or(false);
                            if bypass {
                                let _ = args.SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_ALWAYS_ALLOW);
                            } else {
                                let _ = args.SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_CANCEL);
                                let _ = p_cert.send_event(AppEvent::CertError { tab_id, url: uri, status: status.0 });
                            }
                            Ok(())
                        },
                    ));
                    let mut tok_c = 0i64;
                    let _ = c14.add_ServerCertificateErrorDetected(&cert_handler, &mut tok_c);
                }

                // Permissões por site (M4): decisão salva no perfil; o WebView2 não guarda nada.
                {
                    let st_perm = app_state.clone();
                    let p_perm = proxy.clone();
                    let pend = app_state.borrow().pending_perms.clone();
                    let seq = app_state.borrow().perm_seq.clone();
                    let perm_handler = PermissionRequestedEventHandler::create(Box::new(
                        move |_sender, args| {
                            let Some(args) = args else {
                                return Ok(());
                            };
                            if let Ok(a3) = args.cast::<ICoreWebView2PermissionRequestedEventArgs3>() {
                                let _ = a3.SetSavesInProfile(false);
                            }
                            let mut p = PWSTR(std::ptr::null_mut());
                            let uri = if args.Uri(&mut p).is_ok() { take_pwstr(p) } else { String::new() };
                            let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                            let _ = args.PermissionKind(&mut kind);
                            let tipo = tipo_permissao(kind.0);
                            let host = site_host(&uri).unwrap_or_default();
                            let decisao = st_perm
                                .try_borrow()
                                .map(|s| decidir_permissao(&s.store, &host, tipo))
                                .unwrap_or(DecisaoPermissao::Bloquear);
                            match decisao {
                                DecisaoPermissao::Permitir => {
                                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                                }
                                DecisaoPermissao::Bloquear => {
                                    let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                                }
                                DecisaoPermissao::Perguntar => match args.GetDeferral() {
                                    Ok(deferral) => {
                                        let id = seq.get().saturating_add(1);
                                        seq.set(id);
                                        pend.borrow_mut().insert(
                                            id,
                                            PendingPerm {
                                                tab_id,
                                                host: host.clone(),
                                                tipo: tipo.to_string(),
                                                args: args.clone(),
                                                deferral,
                                            },
                                        );
                                        let _ = p_perm.send_event(AppEvent::PermissionAsk {
                                            req_id: id,
                                            tab_id,
                                            host,
                                            tipo: tipo.to_string(),
                                        });
                                    }
                                    Err(_) => {
                                        let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY);
                                    }
                                },
                            }
                            Ok(())
                        },
                    ));
                    let mut tok_p = 0i64;
                    let _ = core.add_PermissionRequested(&perm_handler, &mut tok_p);
                }

                // Protocolos externos disparados por iframes/links que não passam pelo
                // NavigationStarting: cancela o diálogo do WebView2 e usa a confirmação do Aero.
                if let Ok(c18) = core.cast::<ICoreWebView2_18>() {
                    let p_ext = proxy.clone();
                    let ext_handler = LaunchingExternalUriSchemeEventHandler::create(Box::new(
                        move |_sender, args| {
                            let Some(args) = args else {
                                return Ok(());
                            };
                            let _ = args.SetCancel(true);
                            let mut p = PWSTR(std::ptr::null_mut());
                            let uri = if args.Uri(&mut p).is_ok() { take_pwstr(p) } else { String::new() };
                            let _ = p_ext.send_event(AppEvent::ExternalProtocol { tab_id: Some(tab_id), uri });
                            Ok(())
                        },
                    ));
                    let mut tok_e = 0i64;
                    let _ = c18.add_LaunchingExternalUriScheme(&ext_handler, &mut tok_e);
                }

                // Bloqueio real de rede (M2): intercepta todos os recursos com o motor adblock.
                if let Ok(c2) = core.cast::<ICoreWebView2_2>() {
                    if let Ok(env) = c2.Environment() {
                        let env_b = env.clone();
                        let block_handler = WebResourceRequestedEventHandler::create(Box::new(
                            move |_sender, args| {
                                let Some(args) = args else {
                                    return Ok(());
                                };
                                let Ok(request) = args.Request() else {
                                    return Ok(());
                                };
                                let mut p = PWSTR(std::ptr::null_mut());
                                if request.Uri(&mut p).is_err() || p.is_null() {
                                    return Ok(());
                                }
                                let url = p.to_string().unwrap_or_default();
                                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                                let _ = args.ResourceContext(&mut ctx);
                                let tipo = match ctx.0 {
                                    1 => "document",
                                    2 => "stylesheet",
                                    3 => "image",
                                    4 => "media",
                                    5 => "font",
                                    6 => "script",
                                    7 => "xmlhttprequest",
                                    8 => "fetch",
                                    11 => "websocket",
                                    14 => "ping",
                                    _ => "other",
                                };
                                let (enabled, domain) = {
                                    let st = state_for_block.borrow();
                                    let src = st
                                        .tabs
                                        .get(tab_id)
                                        .map(|t| t.url.clone())
                                        .unwrap_or_default();
                                    let dom = site_host(&src).unwrap_or_default();
                                    (st.config.is_blocker_enabled_for(&dom), dom)
                                };
                                if !enabled || domain.is_empty() {
                                    return Ok(());
                                }
                                let origem = format!("https://{domain}/");
                                let bloquear = state_for_block
                                    .borrow()
                                    .blocker
                                    .deve_bloquear(&url, &origem, tipo);
                                if bloquear {
                                    if let Ok(resp) = env_b.CreateWebResourceResponse(
                                        None,
                                        403,
                                        w!("Bloqueado pelo Aero"),
                                        w!(""),
                                    ) {
                                        let _ = args.SetResponse(&resp);
                                        let _ = p_block.send_event(AppEvent::Blocked {
                                            tab_id,
                                            domain,
                                        });
                                    }
                                }
                                Ok(())
                            },
                        ));
                        let mut tok = 0i64;
                        let _ = core.add_WebResourceRequested(&block_handler, &mut tok);
                        let _ = core.AddWebResourceRequestedFilter(
                            w!("*"),
                            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                        );
                    }
                }

                // Downloads próprios (M3): destino configurável, seletor opcional e controle
                // por download (pausar/retomar/cancelar) via ICoreWebView2DownloadOperation.
                if let Ok(c4) = core.cast::<ICoreWebView2_4>() {
                    let state_for_dl = app_state.clone();
                    let p_dl_start = proxy.clone();
                    let p_dl_bytes = proxy.clone();
                    let p_dl_state = proxy.clone();
                    let dl_ops = app_state.borrow().download_ops.clone();
                    let dl_seq = app_state.borrow().download_seq.clone();
                    let dlg_hwnd = HWND(window.hwnd() as *mut _);
                    let dl_handler = DownloadStartingEventHandler::create(Box::new(move |_sender, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let Ok(op) = args.DownloadOperation() else {
                            return Ok(());
                        };
                        let uri = {
                            let mut p = PWSTR(std::ptr::null_mut());
                            if op.Uri(&mut p).is_ok() {
                                take_pwstr(p)
                            } else {
                                String::new()
                            }
                        };
                        let default_path = {
                            let mut p = PWSTR(std::ptr::null_mut());
                            if args.ResultFilePath(&mut p).is_ok() {
                                take_pwstr(p)
                            } else {
                                String::new()
                            }
                        };
                        let default_name = FsPath::new(&default_path)
                            .file_name()
                            .map(|n| sanitize_filename(&n.to_string_lossy()))
                            .filter(|n| !n.is_empty())
                            .unwrap_or_else(|| "download".to_string());
                        let (configured_folder, ask) = {
                            let st = state_for_dl.borrow();
                            (
                                st.config.pasta_downloads.trim().to_string(),
                                st.config.perguntar_onde_salvar,
                            )
                        };
                        let base_dir = if !configured_folder.is_empty()
                            && FsPath::new(&configured_folder).is_dir()
                        {
                            PathBuf::from(configured_folder)
                        } else {
                            default_downloads_dir()
                        };
                        let chosen: PathBuf = if ask {
                            match pick_save_file(dlg_hwnd, &default_name, &base_dir) {
                                Some(p) => p,
                                None => {
                                    let _ = args.SetCancel(true);
                                    return Ok(());
                                }
                            }
                        } else {
                            unique_path(&base_dir, &default_name)
                        };
                        let dest = chosen.to_string_lossy().to_string();
                        if args
                            .SetResultFilePath(&windows::core::HSTRING::from(dest.as_str()))
                            .is_err()
                        {
                            let _ = args.SetCancel(true);
                            return Ok(());
                        }
                        let _ = args.SetHandled(true);

                        let key = dl_seq.get().saturating_add(1);
                        dl_seq.set(key);
                        dl_ops.borrow_mut().insert(key, op.clone());

                        let op_for_bytes = op.clone();
                        let b_key = key;
                        let pb = p_dl_bytes.clone();
                        let mut tok_b = 0i64;
                        let h_bytes = BytesReceivedChangedEventHandler::create(Box::new(move |sender, _| {
                            let op_ref = sender.unwrap_or_else(|| op_for_bytes.clone());
                            let mut recv = 0i64;
                            let mut total = 0i64;
                            let _ = op_ref.BytesReceived(&mut recv);
                            let _ = op_ref.TotalBytesToReceive(&mut total);
                            let _ = pb.send_event(AppEvent::DownloadProgress {
                                op_key: b_key,
                                received: recv.max(0) as u64,
                                total: total.max(0) as u64,
                            });
                            Ok(())
                        }));
                        let _ = op.add_BytesReceivedChanged(&h_bytes, &mut tok_b);

                        let s_key = key;
                        let ps = p_dl_state.clone();
                        let mut tok_s = 0i64;
                        let h_state = StateChangedEventHandler::create(Box::new(move |sender, _| {
                            let Some(op_ref) = sender else {
                                return Ok(());
                            };
                            let mut stt = COREWEBVIEW2_DOWNLOAD_STATE::default();
                            let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON::default();
                            let _ = op_ref.State(&mut stt);
                            let _ = op_ref.InterruptReason(&mut reason);
                            let _ = ps.send_event(AppEvent::DownloadState {
                                op_key: s_key,
                                state: stt.0,
                                reason: reason.0,
                            });
                            Ok(())
                        }));
                        let _ = op.add_StateChanged(&h_state, &mut tok_s);

                        let _ = p_dl_start.send_event(AppEvent::DownloadStarted {
                            op_key: key,
                            url: uri,
                            path: dest,
                        });
                        Ok(())
                    }));
                    let mut tok_dl = 0i64;
                    let _ = c4.add_DownloadStarting(&dl_handler, &mut tok_dl);
                }
            }
        }
        content_views.borrow_mut().insert(tab_id, wv);
    }
}

/// Traduz `COREWEBVIEW2_PERMISSION_KIND` para o nome usado pelo Aero.
fn tipo_permissao(kind: i32) -> &'static str {
    match kind {
        1 => "microfone",
        2 => "camera",
        3 => "localizacao",
        4 => "notificacoes",
        5 => "sensores",
        6 => "area_transferencia",
        7 => "downloads_multiplos",
        8 => "arquivos",
        9 => "reproducao_auto",
        10 => "fontes_locais",
        12 => "janelas",
        _ => "outro",
    }
}

/// Responde um pedido de permissão pendente e libera o deferral do WebView2.
/// Retorna (host, tipo) do pedido respondido.
fn answer_permission(app_state: &Rc<RefCell<AppState>>, id: u64, allow: bool) -> Option<(String, String)> {
    let pend = app_state.borrow().pending_perms.clone();
    let item = pend.borrow_mut().remove(&id)?;
    unsafe {
        let _ = item.args.SetState(if allow {
            COREWEBVIEW2_PERMISSION_STATE_ALLOW
        } else {
            COREWEBVIEW2_PERMISSION_STATE_DENY
        });
        let _ = item.deferral.Complete();
    }
    Some((item.host, item.tipo))
}

fn apply_theme_to_views(
    hwnd: HWND,
    dark: bool,
    mica: bool,
    shell_opt: &Rc<RefCell<Option<WebView>>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
) {
    apply_dwm_sequoia_style(hwnd, dark, mica);
    let theme = if dark { Theme::Dark } else { Theme::Light };
    if let Some(s) = shell_opt.borrow().as_ref() {
        let _ = s.set_theme(theme);
    }
    for wv in content_views.borrow().values() {
        let _ = wv.set_theme(theme);
    }
}

/// Reaplica o tema quando a configuração é "Sistema" e o Windows mudou claro/escuro.
fn sync_system_theme(
    hwnd: HWND,
    app_state: &Rc<RefCell<AppState>>,
    shell_opt: &Rc<RefCell<Option<WebView>>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
) {
    let (changed, dark, mica) = {
        let mut st = app_state.borrow_mut();
        if st.private_mode || st.config.tema != ThemeMode::Sistema {
            return;
        }
        let dark = resolve_is_dark(st.config.tema);
        let changed = st.last_dark != Some(dark);
        st.last_dark = Some(dark);
        (changed, dark, st.config.efeito_translucido)
    };
    if changed {
        tracing::info!(escuro = dark, "tema do Windows mudou; reaplicando");
        apply_theme_to_views(hwnd, dark, mica, shell_opt, content_views);
        push_state_to_shell(shell_opt, &app_state.borrow(), None, false);
    }
}

fn is_web_url(url: &str) -> bool {
    !url.is_empty() && !url.starts_with("aero://") && url != "about:blank"
}

/// Tamanho inicial em DPI lógico, reduzido se não couber na área útil do monitor
/// (ex.: notebooks 1366x768 ou telas com escala 125%/150%).
/// Ajusta a janela criada para caber na área útil do monitor (ex.: 1366x768
/// ou 1920x1080 com escala 125%/150%), preservando os tamanhos mínimos.
fn clamp_window_to_work_area(window: &Window) {
    let scale = window.scale_factor().max(1.0);
    let size = window.inner_size();
    unsafe {
        let mut rc = windows::Win32::Foundation::RECT::default();
        if SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rc as *mut _ as *mut std::ffi::c_void),
            Default::default(),
        )
        .is_ok()
        {
            let avail_w = ((rc.right - rc.left) as f64 - 20.0 * scale).max(560.0 * scale);
            let avail_h = ((rc.bottom - rc.top) as f64 - 20.0 * scale).max(420.0 * scale);
            let mut w = size.width as f64;
            let mut h = size.height as f64;
            if w > avail_w {
                w = avail_w;
            }
            if h > avail_h {
                h = avail_h;
            }
            if (w - size.width as f64).abs() > 1.0 || (h - size.height as f64).abs() > 1.0 {
                window.set_inner_size(LogicalSize::new(w / scale, h / scale));
            }
        }
    }
}

fn pick_wallpaper_file(hwnd: HWND) -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
    };
    let mut buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Imagens (*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif)\0*.png;*.jpg;*.jpeg;*.webp;*.bmp;*.gif\0Todos os arquivos\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "Escolher papel de parede do Aero\0".encode_utf16().collect();
    unsafe {
        let mut ofn: windows::Win32::UI::Controls::Dialogs::OPENFILENAMEW =
            std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<windows::Win32::UI::Controls::Dialogs::OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = PCWSTR(filter.as_ptr());
        ofn.nFilterIndex = 1;
        ofn.lpstrFile = PWSTR(buf.as_mut_ptr());
        ofn.nMaxFile = buf.len() as u32;
        ofn.lpstrTitle = PCWSTR(title.as_ptr());
        ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..len]);
            if !s.is_empty() {
                return Some(std::path::PathBuf::from(s));
            }
        }
    }
    None
}

unsafe fn take_pwstr(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const std::ffi::c_void));
    s
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if trimmed.is_empty() {
        "download".to_string()
    } else if trimmed.chars().count() > 160 {
        trimmed.chars().take(160).collect()
    } else {
        trimmed
    }
}

fn unique_path(dir: &FsPath, filename: &str) -> PathBuf {
    let first = dir.join(filename);
    if !first.exists() {
        return first;
    }
    let p = FsPath::new(filename);
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| filename.to_string());
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    for n in 1..10_000u32 {
        let candidate = dir.join(format!("{stem} ({n}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem}-{}{ext}", now_ms()))
}

fn default_downloads_dir() -> PathBuf {
    unsafe {
        if let Ok(p) = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None) {
            if !p.is_null() {
                let s = take_pwstr(p);
                if !s.is_empty() {
                    let pb = PathBuf::from(s);
                    let _ = std::fs::create_dir_all(&pb);
                    return pb;
                }
            }
        }
    }
    if let Ok(home) = std::env::var("USERPROFILE") {
        let pb = PathBuf::from(home).join("Downloads");
        let _ = std::fs::create_dir_all(&pb);
        return pb;
    }
    std::env::temp_dir()
}

fn pick_save_file(hwnd: HWND, default_name: &str, initial_dir: &FsPath) -> Option<PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };
    let mut buf = vec![0u16; 1024];
    let name: Vec<u16> = default_name.encode_utf16().take(500).collect();
    buf[..name.len()].copy_from_slice(&name);
    let dir: Vec<u16> = initial_dir
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let filter: Vec<u16> = "Todos os arquivos\0*.*\0\0".encode_utf16().collect();
    let title: Vec<u16> = "Salvar download do Aero\0".encode_utf16().collect();
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = PCWSTR(filter.as_ptr());
        ofn.nFilterIndex = 1;
        ofn.lpstrFile = PWSTR(buf.as_mut_ptr());
        ofn.nMaxFile = buf.len() as u32;
        ofn.lpstrInitialDir = PCWSTR(dir.as_ptr());
        ofn.lpstrTitle = PCWSTR(title.as_ptr());
        ofn.Flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;
        if GetSaveFileNameW(&mut ofn).as_bool() {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..len]);
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

fn pick_folder(hwnd: HWND) -> Option<PathBuf> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
        let opts = dialog.GetOptions().ok()?;
        dialog
            .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | windows::Win32::UI::Shell::FOS_PATHMUSTEXIST)
            .ok()?;
        dialog.Show(Some(hwnd)).ok()?;
        let item = dialog.GetResult().ok()?;
        let p = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = take_pwstr(p);
        if s.is_empty() {
            None
        } else {
            Some(PathBuf::from(s))
        }
    }
}

fn pick_bookmarks_file(hwnd: HWND) -> Option<PathBuf> {
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };
    let mut buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Favoritos (*.html;*.htm;*.json)\0*.html;*.htm;*.json\0Todos os arquivos\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "Importar favoritos para o Aero\0".encode_utf16().collect();
    unsafe {
        let mut ofn: OPENFILENAMEW = std::mem::zeroed();
        ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.hwndOwner = hwnd;
        ofn.lpstrFilter = PCWSTR(filter.as_ptr());
        ofn.nFilterIndex = 1;
        ofn.lpstrFile = PWSTR(buf.as_mut_ptr());
        ofn.nMaxFile = buf.len() as u32;
        ofn.lpstrTitle = PCWSTR(title.as_ptr());
        ofn.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn).as_bool() {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..len]);
            if !s.is_empty() {
                return Some(PathBuf::from(s));
            }
        }
    }
    None
}

fn vault_list_for_shell(st: &AppState) -> Vec<serde_json::Value> {
    let Some(db) = &st.db else {
        return Vec::new();
    };
    if st.private_mode {
        return Vec::new();
    }
    let Ok(recs) = db.vault_list() else {
        return Vec::new();
    };
    recs.into_iter()
        .map(|r| match crate::vault::decrypt_payload(&r.blob) {
            Ok(plain) => json!({
                "id": r.id,
                "domain": r.domain,
                "usuario": plain.usuario,
                "created_at": r.created_at,
            }),
            Err(_) => json!({
                "id": r.id,
                "domain": r.domain,
                "usuario": "(não foi possível ler neste usuário do Windows)",
                "created_at": r.created_at,
            }),
        })
        .collect()
}

fn resume_tab(wv: &WebView) {
    unsafe {
        if let Ok(core) = wv.controller().CoreWebView2() {
            if let Ok(c3) = core.cast::<ICoreWebView2_3>() {
                let _ = c3.Resume();
            }
        }
    }
    set_memory_target(wv, false);
}

/// Alvo de memória agressivo (M2): LOW para abas ocultas elegíveis, NORMAL ao ativar.
fn set_memory_target(wv: &WebView, low: bool) {
    unsafe {
        if let Ok(core) = wv.controller().CoreWebView2() {
            if let Ok(c19) = core.cast::<ICoreWebView2_19>() {
                let level = if low {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
                } else {
                    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
                };
                let _ = c19.SetMemoryUsageTargetLevel(level);
            }
        }
    }
}

fn try_suspend_tab(wv: &WebView, tab_id: TabId, proxy: EventLoopProxy<AppEvent>) -> bool {
    unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else {
            return false;
        };
        let Ok(c3) = core.cast::<ICoreWebView2_3>() else {
            return false;
        };
        let handler = TrySuspendCompletedHandler::create(Box::new(move |res, ok| {
            let ok_bool = res.is_ok() && ok;
            let _ = proxy.send_event(AppEvent::SuspendDone {
                tab_id,
                ok: ok_bool,
            });
            Ok(())
        }));
        c3.TrySuspend(&handler).is_ok()
    }
}

fn suspend_idle_tabs(
    app_state: &Rc<RefCell<AppState>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
    proxy: &EventLoopProxy<AppEvent>,
) {
    let now = Instant::now();
    // Exceção: download ativo no navegador não pode ser interrompido por suspensão automática.
    if app_state
        .borrow()
        .store
        .downloads
        .iter()
        .any(|d| d.state == "em-andamento")
    {
        return;
    }
    // Atualiza o estado real de áudio/vídeo das abas em segundo plano (ICoreWebView2_8).
    {
        let ids: Vec<TabId> = app_state
            .borrow()
            .tabs
            .tabs
            .iter()
            .filter(|t| t.state == TabState::Background)
            .map(|t| t.id)
            .collect();
        for id in ids {
            let playing = content_views
                .borrow()
                .get(&id)
                .map(|wv| unsafe {
                    wv.controller()
                        .CoreWebView2()
                        .ok()
                        .and_then(|core| core.cast::<ICoreWebView2_8>().ok())
                        .and_then(|c8| {
                            let mut b = windows::core::BOOL(0);
                            c8.IsDocumentPlayingAudio(&mut b).ok().map(|_| b.as_bool())
                        })
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            if let Some(t) = app_state.borrow_mut().tabs.get_mut(id) {
                t.is_playing_audio = playing;
            }
        }
    }
    let candidates: Vec<TabId> = {
        let st = app_state.borrow();
        let threshold_secs = st
            .bench_suspend_after_secs
            .unwrap_or((st.config.suspensao_minutos.max(1) as u64) * 60);
        st.tabs
            .tabs
            .iter()
            .filter_map(|t| {
                if st.tabs.active_id == Some(t.id) || t.state != TabState::Background {
                    return None;
                }
                if !t.can_auto_suspend(false, st.config.suspender_fixadas, &st.config.excecoes_suspensao) {
                    return None;
                }
                let since = st.last_active.get(&t.id).copied().unwrap_or(now);
                if now.duration_since(since).as_secs() >= threshold_secs {
                    Some(t.id)
                } else {
                    None
                }
            })
            .collect()
    };
    for tid in candidates {
        let attempted = if let Some(wv) = content_views.borrow().get(&tid) {
            try_suspend_tab(wv, tid, proxy.clone())
        } else {
            false
        };
        if attempted {
            app_state.borrow_mut().last_active.insert(tid, now);
        } else if let Some(wv) = content_views.borrow().get(&tid) {
            // Fallback quando TrySuspend não está disponível ou falhou ao iniciar.
            set_memory_target(wv, true);
        }
    }
}

fn clear_site_data(wv: &WebView, domain: &str) {
    let script = r#"
(function(){
  try { localStorage.clear(); sessionStorage.clear(); } catch(e) {}
  try {
    if (window.indexedDB && indexedDB.databases) {
      indexedDB.databases().then(function(dbs){
        dbs.forEach(function(d){ if (d && d.name) indexedDB.deleteDatabase(d.name); });
      }).catch(function(){});
    }
  } catch(e) {}
  try {
    if (window.caches) caches.keys().then(function(ks){ ks.forEach(function(k){ caches.delete(k); }); }).catch(function(){});
  } catch(e) {}
  return true;
})();
"#;
    let _ = wv.evaluate_script(script);
    unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else {
            return;
        };
        let Ok(c2) = core.cast::<ICoreWebView2_2>() else {
            return;
        };
        let Ok(cm) = c2.CookieManager() else {
            return;
        };
        let uri = format!("https://{domain}/");
        let p_cm = cm.clone();
        let handler = GetCookiesCompletedHandler::create(Box::new(move |res, list| {
            if res.is_ok() {
                if let Some(list) = list {
                    let mut count = 0u32;
                    let mut cookie_names: Vec<(String, String, String)> = Vec::new();
                    let _ = list.Count(&mut count);
                    for i in 0..count {
                        if let Ok(cookie) = list.GetValueAtIndex(i) {
                            let read = |f: fn(&webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Cookie, *mut PWSTR) -> windows::core::Result<()>| -> Option<String> {
                                let mut p = PWSTR(std::ptr::null_mut());
                                if f(&cookie, &mut p).is_ok() && !p.is_null() {
                                    p.to_string().ok()
                                } else {
                                    None
                                }
                            };
                            let name = read(|c, p| c.Name(p));
                            let dom = read(|c, p| c.Domain(p));
                            let path = read(|c, p| c.Path(p));
                            if let (Some(n), Some(d), Some(p)) = (name, dom, path) {
                                cookie_names.push((n, d, p));
                            }
                        }
                    }
                    for (n, d, p) in cookie_names {
                        let name_w = windows::core::HSTRING::from(n.as_str());
                        let dom_w = windows::core::HSTRING::from(d.as_str());
                        let path_w = windows::core::HSTRING::from(p.as_str());
                        let _ = p_cm.DeleteCookiesWithDomainAndPath(&name_w, &dom_w, &path_w);
                    }
                }
            }
            Ok(())
        }));
        let uri_w = windows::core::HSTRING::from(uri.as_str());
        let _ = cm.GetCookies(&uri_w, &handler);
    }
}



fn apply_layout(
    window: &Window,
    hwnd: HWND,
    shell_opt: &Rc<RefCell<Option<WebView>>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
    st: &AppState,
) {
    let size = window.inner_size();
    let w = size.width.max(1);
    let h = size.height.max(1);
    if let Some(shell) = shell_opt.borrow().as_ref() {
        let _ = shell.set_bounds(Rect {
            position: Position::Physical(PhysicalPosition::new(0, 0)),
            size: Size::Physical(PhysicalSize::new(w, h)),
        });
    }

    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let scale = |logical: i32| ((logical.max(0) as u32 * dpi) / 96) as i32;
    let bar_px = scale(st.layout.bar_h_logical);
    let sb_px = scale(st.layout.sidebar_w_logical);
    let cw = (w as i32 - sb_px).max(1) as u32;
    let ch = (h as i32 - bar_px).max(1) as u32;

    let active = st.tabs.active_id;
    let views = content_views.borrow();
    for (tid, wv) in views.iter() {
        let show = st.layout.content_visible && active == Some(*tid);
        if show {
            let _ = wv.set_bounds(Rect {
                position: Position::Physical(PhysicalPosition::new(sb_px, bar_px)),
                size: Size::Physical(PhysicalSize::new(cw, ch)),
            });
            // wry 0.58 cria o contêiner do WebView com with_visible(false) sem WS_VISIBLE;
            // set_visible mostra o HWND contêiner e o conteúdo (SetIsVisible sozinho não mostrava).
            let _ = wv.set_visible(true);
            set_memory_target(wv, false);
        } else {
            let _ = wv.set_visible(false);
            if st.config.suspensao_ativa && active != Some(*tid) {
                let eligible = st
                    .tabs
                    .get(*tid)
                    .map(|t| {
                        t.can_auto_suspend(
                            false,
                            st.config.suspender_fixadas,
                            &st.config.excecoes_suspensao,
                        )
                    })
                    .unwrap_or(false);
                if eligible {
                    set_memory_target(wv, true);
                }
            }
        }
    }
}

fn hide_all_content(content_views: &Rc<RefCell<HashMap<TabId, WebView>>>) {
    for wv in content_views.borrow().values() {
        let _ = wv.set_visible(false);
    }
}

fn sync_tab_history(
    tab_id: TabId,
    app_state: &Rc<RefCell<AppState>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
) {
    let (back, fwd) = if let Some(wv) = content_views.borrow().get(&tab_id) {
        unsafe {
            if let Ok(core) = wv.controller().CoreWebView2() {
                let mut b = windows::core::BOOL(0);
                let mut f = windows::core::BOOL(0);
                let _ = core.CanGoBack(&mut b);
                let _ = core.CanGoForward(&mut f);
                (b.as_bool(), f.as_bool())
            } else {
                (false, false)
            }
        }
    } else {
        (false, false)
    };
    if let Some(t) = app_state.borrow_mut().tabs.get_mut(tab_id) {
        t.can_go_back = back;
        t.can_go_forward = fwd;
    }
}

fn push_state_to_shell(
    shell_opt: &Rc<RefCell<Option<WebView>>>,
    st: &AppState,
    force_overlay: Option<&str>,
    reset_overlay: bool,
) {
    let effective_theme = if st.private_mode || resolve_is_dark(st.config.tema) {
        "escuro"
    } else {
        "claro"
    };
    let tabs_json: Vec<serde_json::Value> = st
        .tabs
        .visible_tabs()
        .into_iter()
        .map(|t| {
            json!({
                "id": t.id.0,
                "url": t.url,
                "title": t.title,
                "pinned": t.pinned,
                "state": match t.state {
                    TabState::Active => "active",
                    TabState::Background => "background",
                    TabState::Suspended => "suspended",
                    TabState::Crashed => "crashed",
                },
                "can_go_back": t.can_go_back,
                "can_go_forward": t.can_go_forward,
                "is_loading": t.is_loading,
                "blocked_count": t.blocked_count,
            })
        })
        .collect();

    let payload = json!({
        "type": "state",
        "force_overlay": force_overlay,
        "reset_overlay": reset_overlay,
        "state": {
            "focused": st.focused,
            "private_mode": st.private_mode,
            "effective_theme": effective_theme,
            "tabs": tabs_json,
            "active_id": st.tabs.active_id.map(|i| i.0),
            "groups": st.tabs.groups,
            "active_group_id": st.tabs.active_group_id,
            "recently_closed": st.tabs.recently_closed,
            "config": st.config,
            "store": st.store,
            "vault": vault_list_for_shell(st),
            "versao": env!("CARGO_PKG_VERSION"),
            "atualizacao_assinada": aero_core::update::CHAVE_PUBLICA_ATUALIZACAO.is_some(),
            "portatil": crate::update_github::eh_portatil(),
            "error_state": st.error_state.as_ref().map(|e| json!({
                "title": e.title,
                "desc": e.desc,
                "kind": e.kind,
                "host": e.host,
                "can_proceed": e.can_proceed,
            })),
            "cert_inseguros": st.cert_bypass.iter().collect::<Vec<_>>(),
        }
    });
    eval_shell(shell_opt, &payload);
}

fn eval_shell(shell_opt: &Rc<RefCell<Option<WebView>>>, payload: &serde_json::Value) {
    if let Some(shell) = shell_opt.borrow().as_ref() {
        let script = format!("window.__AERO_RECEIVE && window.__AERO_RECEIVE({payload});");
        let _ = shell.evaluate_script(&script);
    }
}

fn capture_preview_async(wv: &WebView, target_overlay: String, proxy: EventLoopProxy<AppEvent>) {
    unsafe {
        let Ok(core) = wv.controller().CoreWebView2() else {
            let _ = proxy.send_event(AppEvent::SnapshotReady { target_overlay, data_url: String::new() });
            return;
        };
        let Ok(stream): Result<IStream, _> = CreateStreamOnHGlobal(Default::default(), true) else {
            let _ = proxy.send_event(AppEvent::SnapshotReady { target_overlay, data_url: String::new() });
            return;
        };
        let stream_read = stream.clone();
        let handler = CapturePreviewCompletedHandler::create(Box::new(move |res| {
            let mut data_url = String::new();
            if res.is_ok() {
                let mut stat = STATSTG::default();
                if stream_read.Stat(&mut stat, STATFLAG_NONAME).is_ok() {
                    let size = stat.cbSize as usize;
                    if size > 0 && size < 8 * 1024 * 1024 {
                        let _ = stream_read.Seek(0, STREAM_SEEK_SET, None);
                        let mut buf = vec![0u8; size];
                        let mut read = 0u32;
                        let _ = stream_read.Read(buf.as_mut_ptr() as *mut _, size as u32, Some(&mut read));
                        buf.truncate(read as usize);
                        data_url = format!("data:image/png;base64,{}", encode_base64(&buf));
                    }
                }
            }
            let _ = proxy.send_event(AppEvent::SnapshotReady { target_overlay, data_url });
            Ok(())
        }));
        let _ = core.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream, &handler);
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn persist_config(st: &AppState, profile: &aero_core::ProfilePaths) {
    if !st.private_mode {
        let _ = st.config.save(&profile.config_file);
    }
}

fn persist_store(st: &AppState, profile: &aero_core::ProfilePaths) {
    if st.private_mode {
        return;
    }
    if let Some(db) = &st.db {
        if let Err(e) = db.save_store(&st.store) {
            tracing::warn!(error = %e, "falha ao salvar aero.db");
            let _ = st.store.save(&profile.store_file);
        }
    } else {
        let _ = st.store.save(&profile.store_file);
    }
}

/// Consulta o GitHub numa thread curta (sem bloquear a janela); resultado volta como evento.
fn start_update_check(proxy: &tao::event_loop::EventLoopProxy<AppEvent>, manual: bool, atraso: Duration) {
    let p = proxy.clone();
    std::thread::spawn(move || {
        if !atraso.is_zero() {
            std::thread::sleep(atraso);
        }
        let result = crate::update_github::verificar_agora(crate::update_github::VERSAO_ATUAL);
        let _ = p.send_event(AppEvent::UpdateChecked { manual, result });
    });
}

fn persist_all(st: &AppState, profile: &aero_core::ProfilePaths) {
    if st.private_mode {
        return;
    }
    let _ = st.config.save(&profile.config_file);
    persist_store(st, profile);
    if let Ok(json) = serde_json::to_string_pretty(&st.tabs.snapshot()) {
        let tmp = profile.session_file.with_extension("json.tmp");
        let _ = std::fs::write(&tmp, json);
        let _ = std::fs::rename(&tmp, &profile.session_file);
    }
}

fn shutdown_all(
    shell_opt: &Rc<RefCell<Option<WebView>>>,
    content_views: &Rc<RefCell<HashMap<TabId, WebView>>>,
    profile: &aero_core::ProfilePaths,
    private_mode: bool,
) {
    for (_, wv) in content_views.borrow_mut().drain() {
        unsafe { let _ = wv.controller().Close(); }
        drop(wv);
    }
    if let Some(shell) = shell_opt.borrow_mut().take() {
        unsafe { let _ = shell.controller().Close(); }
        drop(shell);
    }
    // Em janela privada, o runtime do WebView2 ainda mantém arquivos do perfil
    // temporário abertos enquanto este processo existir. Um auxiliar leve do
    // próprio Aero (--cleanup-dir) apaga a pasta logo após a saída e encerra.
    if private_mode && profile.root_dir.exists() {
        let _ = std::fs::remove_dir_all(&profile.root_dir);
        if profile.root_dir.exists() {
            if let Ok(exe) = std::env::current_exe() {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                let _ = std::process::Command::new(exe)
                    .arg("--cleanup-dir")
                    .arg(&profile.root_dir)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
            }
        }
    }
}

fn local_timestamp() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

#[allow(dead_code)]
fn _unused_theme_mode(_: ThemeMode) {}
