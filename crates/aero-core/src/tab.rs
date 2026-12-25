use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TabId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TabState {
    Active,
    Background,
    Suspended,
    Crashed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabGroup {
    pub id: u64,
    pub nome: String,
    pub cor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabSummary {
    pub id: TabId,
    pub url: String,
    pub title: String,
    pub favicon: String,
    pub pinned: bool,
    pub group_id: Option<u64>,
    pub state: TabState,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub is_loading: bool,
    pub is_playing_audio: bool,
    pub has_download: bool,
    pub zoom_pct: u32,
    pub blocked_count: u32,
    pub last_active_ms: u64,
}

impl TabSummary {
    pub fn new(id: TabId, url: impl Into<String>) -> Self {
        let u = url.into();
        let title = if u == "aero://nova-aba" || u.is_empty() {
            "Nova aba".to_string()
        } else {
            u.clone()
        };
        Self {
            id,
            url: u,
            title,
            favicon: String::new(),
            pinned: false,
            group_id: None,
            state: TabState::Active,
            can_go_back: false,
            can_go_forward: false,
            is_loading: false,
            is_playing_audio: false,
            has_download: false,
            zoom_pct: 100,
            blocked_count: 0,
            last_active_ms: 0,
        }
    }

    /// Determina se a aba pode ser suspensa automaticamente.
    pub fn can_auto_suspend(
        &self,
        is_active: bool,
        suspend_pinned: bool,
        exceptions: &[String],
    ) -> bool {
        if is_active || self.state == TabState::Suspended || self.state == TabState::Crashed {
            return false;
        }
        if self.url == "aero://nova-aba" || self.url == "about:blank" {
            return false;
        }
        if self.pinned && !suspend_pinned {
            return false;
        }
        if self.is_playing_audio || self.has_download {
            return false;
        }
        let domain = crate::nav::extract_domain(&self.url).to_ascii_lowercase();
        if !domain.is_empty() && exceptions.iter().any(|e| e.eq_ignore_ascii_case(&domain)) {
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionSnapshot {
    pub active_index: usize,
    pub active_group_id: Option<u64>,
    pub tabs: Vec<TabSummary>,
    pub groups: Vec<TabGroup>,
}

/// Sessão com várias janelas independentes (M1). `sessao.json` mantém compatibilidade
/// com o formato de uma única janela quando há apenas uma.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionBundle {
    pub janelas: Vec<SessionSnapshot>,
}

/// Gerenciador multiplataforma de abas, grupos e abas fechadas recentemente.
#[derive(Debug, Default)]
pub struct TabManager {
    next_id: u64,
    next_group_id: u64,
    pub tabs: Vec<TabSummary>,
    pub active_id: Option<TabId>,
    pub groups: Vec<TabGroup>,
    pub active_group_id: Option<u64>,
    pub recently_closed: VecDeque<TabSummary>,
}

impl TabManager {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            next_group_id: 1,
            ..Default::default()
        }
    }

    pub fn open_tab(&mut self, url: impl Into<String>, make_active: bool) -> TabId {
        let id = TabId(self.next_id);
        self.next_id += 1;
        let mut tab = TabSummary::new(id, url);
        tab.group_id = self.active_group_id;
        tab.state = if make_active {
            TabState::Active
        } else {
            TabState::Background
        };
        if make_active {
            for t in &mut self.tabs {
                if t.state == TabState::Active {
                    t.state = TabState::Background;
                }
            }
            self.active_id = Some(id);
        }
        self.tabs.push(tab);
        id
    }

    pub fn activate(&mut self, id: TabId) -> bool {
        if !self.tabs.iter().any(|t| t.id == id) {
            return false;
        }
        for t in &mut self.tabs {
            if t.id == id {
                t.state = TabState::Active;
            } else if t.state == TabState::Active {
                t.state = TabState::Background;
            }
        }
        self.active_id = Some(id);
        true
    }

    pub fn close_tab(&mut self, id: TabId) -> Option<TabSummary> {
        let pos = self.tabs.iter().position(|t| t.id == id)?;
        let removed = self.tabs.remove(pos);
        if removed.url != "aero://nova-aba" && !removed.url.is_empty() {
            self.recently_closed.push_front(removed.clone());
            self.recently_closed.truncate(20);
        }
        if self.active_id == Some(id) {
            if self.tabs.is_empty() {
                self.active_id = None;
            } else {
                let next_idx = pos.min(self.tabs.len() - 1);
                let next_id = self.tabs[next_idx].id;
                self.activate(next_id);
            }
        }
        Some(removed)
    }

    pub fn reopen_closed(&mut self) -> Option<TabId> {
        let prev = self.recently_closed.pop_front()?;
        let id = self.open_tab(prev.url, true);
        if let Some(t) = self.get_mut(id) {
            t.title = prev.title;
            t.favicon = prev.favicon;
        }
        Some(id)
    }

    pub fn duplicate_tab(&mut self, id: TabId) -> Option<TabId> {
        let idx = self.tabs.iter().position(|t| t.id == id)?;
        let src = self.tabs[idx].clone();
        let new_id = TabId(self.next_id);
        self.next_id += 1;
        let mut copy = TabSummary::new(new_id, src.url);
        copy.title = src.title;
        copy.favicon = src.favicon;
        copy.group_id = src.group_id;
        copy.zoom_pct = src.zoom_pct;
        for t in &mut self.tabs {
            if t.state == TabState::Active {
                t.state = TabState::Background;
            }
        }
        self.tabs.insert((idx + 1).min(self.tabs.len()), copy);
        self.active_id = Some(new_id);
        Some(new_id)
    }

    pub fn toggle_pin(&mut self, id: TabId) -> Option<bool> {
        let idx = self.tabs.iter().position(|t| t.id == id)?;
        self.tabs[idx].pinned = !self.tabs[idx].pinned;
        let pinned = self.tabs[idx].pinned;
        // Mantém fixadas agrupadas no início da barra.
        let tab = self.tabs.remove(idx);
        let insert_at = if pinned {
            self.tabs.iter().take_while(|t| t.pinned).count()
        } else {
            self.tabs.iter().take_while(|t| t.pinned).count()
        };
        self.tabs.insert(insert_at, tab);
        Some(pinned)
    }

    pub fn reorder(&mut self, from_id: TabId, to_index: usize) -> bool {
        let Some(from_idx) = self.tabs.iter().position(|t| t.id == from_id) else {
            return false;
        };
        let target = to_index.min(self.tabs.len().saturating_sub(1));
        if from_idx == target {
            return false;
        }
        let tab = self.tabs.remove(from_idx);
        self.tabs.insert(target, tab);
        true
    }

    pub fn get(&self, id: TabId) -> Option<&TabSummary> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn get_mut(&mut self, id: TabId) -> Option<&mut TabSummary> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }

    pub fn active(&self) -> Option<&TabSummary> {
        let id = self.active_id?;
        self.get(id)
    }

    pub fn active_mut(&mut self) -> Option<&mut TabSummary> {
        let id = self.active_id?;
        self.get_mut(id)
    }

    pub fn create_group(&mut self, nome: impl Into<String>, cor: impl Into<String>) -> TabGroup {
        let g = TabGroup {
            id: self.next_group_id,
            nome: nome.into(),
            cor: cor.into(),
        };
        self.next_group_id += 1;
        self.groups.push(g.clone());
        g
    }

    pub fn delete_group(&mut self, id: u64) {
        self.groups.retain(|g| g.id != id);
        for t in &mut self.tabs {
            if t.group_id == Some(id) {
                t.group_id = None;
            }
        }
        if self.active_group_id == Some(id) {
            self.active_group_id = None;
        }
    }

    pub fn visible_tabs(&self) -> Vec<&TabSummary> {
        match self.active_group_id {
            None => self.tabs.iter().filter(|t| t.group_id.is_none()).collect(),
            Some(gid) => self.tabs.iter().filter(|t| t.group_id == Some(gid)).collect(),
        }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let active_index = self
            .active_id
            .and_then(|aid| self.tabs.iter().position(|t| t.id == aid))
            .unwrap_or(0);
        SessionSnapshot {
            active_index,
            active_group_id: self.active_group_id,
            tabs: self.tabs.clone(),
            groups: self.groups.clone(),
        }
    }

    pub fn restore(&mut self, snap: SessionSnapshot) {
        self.tabs.clear();
        self.groups = snap.groups;
        self.next_group_id = self.groups.iter().map(|g| g.id).max().unwrap_or(0) + 1;
        self.active_group_id = snap.active_group_id;
        for mut t in snap.tabs {
            let new_id = TabId(self.next_id);
            self.next_id += 1;
            t.id = new_id;
            t.state = TabState::Background;
            t.is_loading = false;
            self.tabs.push(t);
        }
        if !self.tabs.is_empty() {
            let idx = snap.active_index.min(self.tabs.len() - 1);
            let id = self.tabs[idx].id;
            self.activate(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abre_ativa_fecha_e_reabre_aba() {
        let mut mgr = TabManager::new();
        let a = mgr.open_tab("https://example.com/", true);
        let b = mgr.open_tab("https://rust-lang.org/", true);
        assert_eq!(mgr.active_id, Some(b));
        mgr.close_tab(b);
        assert_eq!(mgr.active_id, Some(a));
        let reopened = mgr.reopen_closed().expect("deve reabrir");
        assert_eq!(mgr.get(reopened).unwrap().url, "https://rust-lang.org/");
    }

    #[test]
    fn reordenar_e_fixar_abas() {
        let mut mgr = TabManager::new();
        let a = mgr.open_tab("https://a.com/", true);
        let b = mgr.open_tab("https://b.com/", false);
        let c = mgr.open_tab("https://c.com/", false);
        assert!(mgr.reorder(c, 0));
        assert_eq!(mgr.tabs[0].id, c);
        assert_eq!(mgr.toggle_pin(b), Some(true));
        assert_eq!(mgr.tabs[0].id, b);
        assert!(mgr.tabs[0].pinned);
        assert_eq!(mgr.tabs.len(), 3);
        let _ = a;
    }

    #[test]
    fn excecoes_de_suspensao() {
        let mut tab = TabSummary::new(TabId(1), "https://youtube.com/watch?v=1");
        assert!(tab.can_auto_suspend(false, false, &[]));
        assert!(!tab.can_auto_suspend(true, false, &[]));
        tab.is_playing_audio = true;
        assert!(!tab.can_auto_suspend(false, false, &[]));
        tab.is_playing_audio = false;
        assert!(!tab.can_auto_suspend(false, false, &["youtube.com".into()]));
    }
}
