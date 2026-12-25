//! Núcleo multiplataforma do navegador Aero.
//!
//! Proibido depender de Win32, COM, `tao` ou `wry` aqui.
//! No futuro porte para LaxOS/Linux, `aero-core` será reutilizado integralmente.

pub mod config;
pub mod credentials;
pub mod data;
pub mod import;
pub mod nav;
pub mod blocker;
pub mod error_page;
pub mod profile;
pub mod security;
pub mod storage;
pub mod tab;
pub mod update;

pub use config::{AeroConfig, SearchEngine, StartPageSections, TabLayoutMode, ThemeMode};
pub use credentials::{build_autofill_script, exact_domain_match, normalize_host, VaultPayload};
pub use data::{
    AeroStore, BookmarkItem, DownloadItem, HistoryEntry, PrivacySiteStats, ReadingListItem,
    SitePermission,
};
pub use import::{ImportedBookmark, ImportSummary};
pub use storage::{AeroDb, VaultRecord, SCHEMA_VERSION};
pub use nav::{
    classify_address_input, display_url_for_bar, extract_domain, internal_to_webview_url,
    is_external_scheme, AddressAction,
};
pub use profile::ProfilePaths;
pub use security::{
    classificar_protocolo_externo, decidir_permissao, descricao_permissao, eh_erro_certificado,
    mensagem_erro_certificado, DecisaoPermissao, ProtocoloExterno,
};
pub use tab::{SessionBundle, SessionSnapshot, TabGroup, TabId, TabManager, TabState, TabSummary};
