use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkItem {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub folder: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingListItem {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub excerpt: String,
    pub added_at: String,
    pub read: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visited_at: String,
    pub visit_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadItem {
    pub id: u64,
    pub filename: String,
    pub url: String,
    pub path: String,
    pub received_bytes: u64,
    pub total_bytes: u64,
    pub state: String, // "em-andamento" | "concluido" | "pausado" | "cancelado" | "erro"
    pub dangerous: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacySiteStats {
    pub domain: String,
    pub blocked_trackers: u32,
    pub last_seen: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SitePermission {
    pub domain: String,
    pub camera: String,      // "perguntar" | "permitir" | "bloquear"
    pub microfone: String,
    pub localizacao: String,
    pub notificacoes: String,
    pub reproducao_auto: String,
    pub zoom_pct: u32,
}

impl SitePermission {
    /// Padrão privado do Aero (M4): nada é liberado sem o usuário. Câmera, microfone,
    /// localização e notificações perguntam a cada pedido; reprodução automática é bloqueada.
    pub fn default_for(domain: impl Into<String>) -> Self {
        Self {
            domain: domain.into(),
            camera: "perguntar".into(),
            microfone: "perguntar".into(),
            localizacao: "perguntar".into(),
            notificacoes: "perguntar".into(),
            reproducao_auto: "bloquear".into(),
            zoom_pct: 100,
        }
    }

    pub fn get_permission(&self, kind: &str) -> &str {
        match kind {
            "camera" => &self.camera,
            "microfone" => &self.microfone,
            "localizacao" => &self.localizacao,
            "notificacoes" => &self.notificacoes,
            "reproducao_auto" => &self.reproducao_auto,
            _ => "bloquear",
        }
    }

    pub fn set_permission(&mut self, kind: &str, value: &str) {
        let v = match value {
            "permitir" | "allow" => "permitir",
            "perguntar" | "ask" => "perguntar",
            _ => "bloquear",
        };
        match kind {
            "camera" => self.camera = v.into(),
            "microfone" => self.microfone = v.into(),
            "localizacao" => self.localizacao = v.into(),
            "notificacoes" => self.notificacoes = v.into(),
            "reproducao_auto" => self.reproducao_auto = v.into(),
            _ => {}
        }
    }
}

/// Dados locais do usuário persistidos no perfil (sem telemetria, sem nuvem).
/// No M3 histórico/favoritos/downloads migram para SQLite (`rusqlite`) mantendo esta interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AeroStore {
    pub next_id: u64,
    pub bookmarks: Vec<BookmarkItem>,
    pub reading_list: Vec<ReadingListItem>,
    pub history: Vec<HistoryEntry>,
    pub downloads: Vec<DownloadItem>,
    pub privacy_stats: Vec<PrivacySiteStats>,
    pub site_permissions: Vec<SitePermission>,
}

impl Default for AeroStore {
    fn default() -> Self {
        Self {
            next_id: 1,
            bookmarks: Vec::new(),
            reading_list: Vec::new(),
            history: Vec::new(),
            downloads: Vec::new(),
            privacy_stats: Vec::new(),
            site_permissions: Vec::new(),
        }
    }
}

impl AeroStore {
    /// Verdadeiro quando o perfil ainda não tem nenhum dado persistido.
    pub fn is_empty(&self) -> bool {
        self.bookmarks.is_empty()
            && self.reading_list.is_empty()
            && self.history.is_empty()
            && self.downloads.is_empty()
            && self.privacy_stats.is_empty()
            && self.site_permissions.is_empty()
    }

    pub fn load(path: &Path) -> Self {
        let Ok(raw) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        // Aceita arquivos salvos por editores do Windows que incluem BOM UTF-8.
        let clean = raw.trim_start_matches('\u{feff}');
        serde_json::from_str(clean).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn add_bookmark(&mut self, title: &str, url: &str, folder: &str) -> BookmarkItem {
        let id = self.next_id;
        self.next_id += 1;
        let palette = ["#007AFF", "#0F766E", "#5856D6", "#FF9500", "#FF3B30", "#30B0C7"];
        let color = palette[(id as usize) % palette.len()].to_string();
        let item = BookmarkItem {
            id,
            title: title.to_string(),
            url: url.to_string(),
            folder: folder.to_string(),
            color,
        };
        self.bookmarks.push(item.clone());
        item
    }

    pub fn remove_bookmark(&mut self, id: u64) {
        self.bookmarks.retain(|b| b.id != id);
    }

    pub fn toggle_reading_list(&mut self, title: &str, url: &str, added_at: &str) -> bool {
        if let Some(pos) = self.reading_list.iter().position(|r| r.url == url) {
            self.reading_list.remove(pos);
            false
        } else {
            let id = self.next_id;
            self.next_id += 1;
            self.reading_list.insert(
                0,
                ReadingListItem {
                    id,
                    title: title.to_string(),
                    url: url.to_string(),
                    excerpt: String::new(),
                    added_at: added_at.to_string(),
                    read: false,
                },
            );
            true
        }
    }

    pub fn record_visit(&mut self, url: &str, title: &str, visited_at: &str) {
        if url.is_empty() || url.starts_with("aero://") || url == "about:blank" {
            return;
        }
        if let Some(existing) = self.history.iter_mut().find(|h| h.url == url) {
            existing.visit_count += 1;
            existing.visited_at = visited_at.to_string();
            if !title.trim().is_empty() {
                existing.title = title.to_string();
            }
            let moved = existing.clone();
            self.history.retain(|h| h.url != url);
            self.history.insert(0, moved);
        } else {
            self.history.insert(
                0,
                HistoryEntry {
                    url: url.to_string(),
                    title: if title.trim().is_empty() {
                        url.to_string()
                    } else {
                        title.to_string()
                    },
                    visited_at: visited_at.to_string(),
                    visit_count: 1,
                },
            );
        }
        self.history.truncate(500);
    }

    /// Zoom persistido por site (domínio normalizado em minúsculas).
    pub fn site_zoom(&self, domain: &str) -> Option<u32> {
        let d = domain.trim().to_ascii_lowercase();
        self.site_permissions
            .iter()
            .find(|p| p.domain.eq_ignore_ascii_case(&d))
            .and_then(|p| if p.zoom_pct == 0 { None } else { Some(p.zoom_pct) })
    }

    pub fn set_site_zoom(&mut self, domain: &str, zoom_pct: u32) {
        let d = domain.trim().to_ascii_lowercase();
        if d.is_empty() {
            return;
        }
        let z = zoom_pct.clamp(50, 250);
        if let Some(p) = self.site_permissions.iter_mut().find(|p| p.domain.eq_ignore_ascii_case(&d)) {
            p.zoom_pct = z;
        } else {
            let mut p = SitePermission::default_for(&d);
            p.zoom_pct = z;
            self.site_permissions.push(p);
        }
    }

    pub fn get_site_permission(&self, domain: &str) -> SitePermission {
        let d = domain.trim().to_ascii_lowercase();
        self.site_permissions
            .iter()
            .find(|p| p.domain.eq_ignore_ascii_case(&d))
            .cloned()
            .unwrap_or_else(|| SitePermission::default_for(d))
    }

    /// Atualiza uma permissão por site. Retorna `true` quando o valor foi aceito.
    pub fn set_site_permission(&mut self, domain: &str, kind: &str, value: &str) -> bool {
        if !matches!(
            kind,
            "camera" | "microfone" | "localizacao" | "notificacoes" | "reproducao_auto"
        ) {
            return false;
        }
        let d = domain.trim().to_ascii_lowercase();
        if d.is_empty() {
            return false;
        }
        if !self.site_permissions.iter().any(|p| p.domain.eq_ignore_ascii_case(&d)) {
            self.site_permissions.push(SitePermission::default_for(&d));
        }
        if let Some(p) = self.site_permissions.iter_mut().find(|p| p.domain.eq_ignore_ascii_case(&d)) {
            p.set_permission(kind, value);
        }
        true
    }

    pub fn remove_site_permission(&mut self, domain: &str) {
        let d = domain.trim().to_ascii_lowercase();
        self.site_permissions.retain(|p| !p.domain.eq_ignore_ascii_case(&d));
    }

    /// Contabiliza bloqueios reais do motor adblock para o domínio de origem.
    pub fn record_blocked(&mut self, domain: &str, count: u32, timestamp: &str) {
        let d = domain.trim().to_ascii_lowercase();
        if d.is_empty() || count == 0 {
            return;
        }
        if let Some(s) = self
            .privacy_stats
            .iter_mut()
            .find(|s| s.domain.eq_ignore_ascii_case(&d))
        {
            s.blocked_trackers = s.blocked_trackers.saturating_add(count);
            s.last_seen = timestamp.to_string();
        } else {
            self.privacy_stats.push(PrivacySiteStats {
                domain: d,
                blocked_trackers: count,
                last_seen: timestamp.to_string(),
            });
        }
    }

    pub fn frequently_visited(&self, limit: usize) -> Vec<HistoryEntry> {
        let mut items = self.history.clone();
        items.sort_by(|a, b| b.visit_count.cmp(&a.visit_count));
        items.truncate(limit);
        items
    }

    pub fn total_blocked(&self) -> u32 {
        self.privacy_stats.iter().map(|s| s.blocked_trackers).sum()
    }

    pub fn suggest_local(&self, query: &str, limit: usize) -> Vec<(String, String, String)> {
        let q = query.trim().to_ascii_lowercase();
        let mut out = Vec::new();
        for b in &self.bookmarks {
            if q.is_empty()
                || b.title.to_ascii_lowercase().contains(&q)
                || b.url.to_ascii_lowercase().contains(&q)
            {
                out.push(("favorito".into(), b.title.clone(), b.url.clone()));
                if out.len() >= limit {
                    return out;
                }
            }
        }
        for h in &self.history {
            if (q.is_empty()
                || h.title.to_ascii_lowercase().contains(&q)
                || h.url.to_ascii_lowercase().contains(&q))
                && !out.iter().any(|(_, _, u)| u == &h.url)
            {
                out.push(("historico".into(), h.title.clone(), h.url.clone()));
                if out.len() >= limit {
                    return out;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn favoritos_historico_e_sugestoes_locais() {
        let mut store = AeroStore::default();
        let b = store.add_bookmark("Rust", "https://rust-lang.org/", "Favoritos");
        store.record_visit("https://example.com/", "Exemplo", "2026-12-23T17:00");
        store.record_visit("https://example.com/", "Exemplo Atualizado", "2026-12-23T17:05");
        assert_eq!(store.history[0].visit_count, 2);
        assert_eq!(store.suggest_local("exem", 5).len(), 1);
        store.remove_bookmark(b.id);
        assert!(store.bookmarks.is_empty());
    }

    #[test]
    fn zoom_e_permissoes_por_site() {
        let mut store = AeroStore::default();
        assert_eq!(store.site_zoom("exemplo.com"), None);
        store.set_site_zoom("Exemplo.com", 125);
        assert_eq!(store.site_zoom("exemplo.com"), Some(125));
        let mut p = store.get_site_permission("exemplo.com");
        assert_eq!(p.camera, "perguntar");
        assert_eq!(p.reproducao_auto, "bloquear");
        assert!(store.set_site_permission("Exemplo.com", "camera", "permitir"));
        p = store.get_site_permission("exemplo.com");
        assert_eq!(p.camera, "permitir");
        assert!(store.set_site_permission("exemplo.com", "notificacoes", "perguntar"));
        assert_eq!(store.get_site_permission("exemplo.com").notificacoes, "perguntar");
        assert!(!store.set_site_permission("exemplo.com", "invalida", "permitir"));
        assert_eq!(store.site_zoom("exemplo.com"), Some(125));
        store.remove_site_permission("exemplo.com");
        assert_eq!(store.site_zoom("exemplo.com"), None);
    }

    #[test]
    fn registra_bloqueios_por_dominio() {
        let mut store = AeroStore::default();
        store.record_blocked("Exemplo.com", 3, "2026-12-23");
        store.record_blocked("exemplo.com", 2, "2026-12-24");
        assert_eq!(store.privacy_stats.len(), 1);
        assert_eq!(store.privacy_stats[0].blocked_trackers, 5);
        assert_eq!(store.total_blocked(), 5);
        store.record_blocked("", 4, "x");
        assert_eq!(store.privacy_stats.len(), 1);
    }
}
