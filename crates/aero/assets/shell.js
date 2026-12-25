(function () {
  const send = (msg) => {
    if (window.chrome && window.chrome.webview) {
      window.chrome.webview.postMessage(JSON.stringify(msg));
    }
  };

  const ICONS = {
    lock: '<svg class="lock-inline" viewBox="0 0 20 20"><rect x="4.5" y="9" width="11" height="7.5" rx="2"/><path d="M7 9V6.8a3 3 0 016 0V9"/></svg>',
    shield: '<svg viewBox="0 0 20 20"><path d="M10 3l6 2.5v4.8c0 3.7-2.6 6.2-6 7.2-3.4-1-6-3.5-6-7.2V5.5L10 3z"/></svg>',
    reload: '<svg viewBox="0 0 20 20"><path d="M15.5 10a5.5 5.5 0 11-1.5-3.8"/><path d="M15.5 4.2v3.3h-3.3"/></svg>',
    stop: '<svg viewBox="0 0 20 20"><path d="M6 6l8 8M14 6l-8 8"/></svg>',
    close: '<svg viewBox="0 0 10 10"><path d="M2.2 2.2l5.6 5.6M7.8 2.2l-5.6 5.6"/></svg>',
    home: '<svg viewBox="0 0 20 20"><path d="M4 9.5L10 4l6 5.5v6a1 1 0 01-1 1h-3.5v-4.5h-3V16.5H5a1 1 0 01-1-1v-6z"/></svg>',
    plus: '<svg viewBox="0 0 20 20"><path d="M10 4.5v11M4.5 10h11"/></svg>',
    trash: '<svg width="13" height="13" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6"><path d="M4.5 6h11M8 6V4h4v2M6.5 6l.7 10.5h5.6l.7-10.5"/></svg>',
    star: '<svg viewBox="0 0 20 20"><path d="M10 3.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7-4.2-2.2-4.2 2.2.8-4.7-3.4-3.3 4.7-.7L10 3.2z"/></svg>',
    search: '<svg viewBox="0 0 20 20"><circle cx="9" cy="9" r="5"/><path d="M13 13l3.5 3.5"/></svg>',
    glasses: '<svg viewBox="0 0 20 20"><circle cx="6.2" cy="10.5" r="2.8"/><circle cx="13.8" cy="10.5" r="2.8"/><path d="M9 10.5h2"/></svg>',
    key: '<svg viewBox="0 0 20 20"><circle cx="7.5" cy="10" r="3"/><path d="M10.5 10h6.5M14.5 10v2.5"/></svg>',
    gear: '<svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="2.6"/><path d="M10 3v2M10 15v2M3 10h2M15 10h2"/></svg>',
    globe: '<svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="6.5"/><path d="M3.5 10h13M10 3.5c2 2.2 2 10.8 0 13M10 3.5c-2 2.2-2 10.8 0 13"/></svg>',
    layers: '<svg viewBox="0 0 20 20"><rect x="3.5" y="4" width="13" height="4.5" rx="1.2"/><rect x="3.5" y="11" width="13" height="4.5" rx="1.2"/></svg>',
    sliders: '<svg viewBox="0 0 20 20"><path d="M4 6h12M4 10h12M4 14h12"/><circle cx="8" cy="6" r="1.5"/><circle cx="13" cy="10" r="1.5"/><circle cx="9.5" cy="14" r="1.5"/></svg>',
    puzzle: '<svg viewBox="0 0 20 20"><path d="M7 4.5a1.5 1.5 0 013 0V6h4v4h1.5a1.5 1.5 0 010 3H14v3H4v-4h1.5a1.5 1.5 0 000-3H4V6h3V4.5z"/></svg>',
    download: '<svg viewBox="0 0 20 20"><path d="M10 3.5v9M6.8 9.3L10 12.5l3.2-3.2M4 15.5h12"/></svg>',
    clock: '<svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="6.5"/><path d="M10 6.5V10l2.5 1.8"/></svg>',
    info: '<svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="6.5"/><path d="M10 9v4.5M10 6.7h.01"/></svg>',
    edit: '<svg viewBox="0 0 20 20"><path d="M4 16h3l8.5-8.5-3-3L4 13v3z"/></svg>',
  };

  let state = {
    focused: true,
    private_mode: false,
    effective_theme: "claro",
    sidebar_open: false,
    sidebar_section: "favoritos",
    overlay: "none", // none | settings | overview | menu | privacy | downloads | customize | suggestions
    settings_section: "geral",
    address_focused: false,
    tabs: [],
    active_id: 1,
    groups: [],
    active_group_id: null,
    recently_closed: [],
    config: {},
    store: { bookmarks: [], reading_list: [], history: [], downloads: [], privacy_stats: [], site_permissions: [] },
    vault: [],
    vault_revealed: {},
    pending_pw: null,
    error_state: null,
    suggestions: [],
    find_open: false,
    find_count: "0/0",
    snapshot_url: "",
    sidebar_search: "",
    reading_filter: "todos",
    overview_query: "",
    ctx_menu: null, // { x, y, items: [...] }
    modal_open: false,
    cert_inseguros: [],
  };
  const PERM_LABELS = {
    camera: "Câmera",
    microfone: "Microfone",
    localizacao: "Localização",
    notificacoes: "Notificações",
    reproducao_auto: "Reprodução automática",
  };
  const PERM_VALUES = [["perguntar", "Perguntar"], ["permitir", "Permitir"], ["bloquear", "Bloquear"]];


  const el = (id) => document.getElementById(id);
  const esc = (s) => String(s || "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  const colorFor = (str) => {
    const pal = ["#007AFF", "#0F766E", "#5856D6", "#FF9500", "#FF3B30", "#30B0C7", "#AF52DE"];
    let h = 0;
    for (let i = 0; i < (str || "").length; i++) h = (h * 31 + str.charCodeAt(i)) | 0;
    return pal[Math.abs(h) % pal.length];
  };
  const domainOf = (u) => {
    if (!u || u === "aero://nova-aba" || u === "about:blank") return "";
    if (u.startsWith("aero://")) return u;
    try { return new URL(u).hostname.replace(/^www\./, ""); } catch { return u; }
  };
  const initialOf = (title, url) => {
    const s = (domainOf(url) || title || "A").trim();
    return s ? s[0].toUpperCase() : "A";
  };
  const activeTab = () => state.tabs.find((t) => t.id === state.active_id) || state.tabs[0];

  let toastTimer = null;
  function showToast(msg) {
    const t = el("toast");
    t.textContent = msg;
    t.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => t.classList.remove("show"), 2000);
  }

  function applyThemeAndFlags() {
    const root = document.documentElement;
    root.setAttribute("data-theme", state.private_mode ? "escuro" : state.effective_theme);
    root.setAttribute("data-private", state.private_mode ? "true" : "false");
    root.setAttribute("data-opaque", state.config.efeito_translucido === false ? "true" : "false");
    root.setAttribute("data-reduced-motion", state.config.movimento_reduzido ? "true" : "false");
    const scale = Math.max(0.85, Math.min(1.4, (state.config.escala_fonte_pct || 100) / 100));
    root.style.setProperty("--ui-scale", String(scale));
    el("app").classList.toggle("focused", !!state.focused);
  }

  function notifyLayout() {
    const sep = state.config.layout_abas === "separado";
    const barH = sep ? 86 : 52;
    const sbW = state.sidebar_open ? 264 : 0;
    const findH = state.find_open ? 0 : 0;
    const at = activeTab();
    const isInternal = !at || !at.url || at.url.startsWith("aero://") || at.url === "about:blank";
    // O conteúdo web é uma janela filha por cima da casca: esconde enquanto há modal.
    const blockedByOverlay = state.overlay !== "none" || !!state.error_state || isInternal || state.modal_open;
    send({
      type: "layout",
      bar_h: barH,
      sidebar_w: sbW,
      find_h: findH,
      content_visible: !blockedByOverlay,
    });
  }

  function closePopovers() {
    if (["menu", "privacy", "downloads", "customize", "suggestions"].includes(state.overlay)) {
      state.overlay = "none";
      renderOverlays();
      notifyLayout();
    }
  }

  // ==================== ADDRESS PILL ====================
  let addressInputEl = null;
  function buildAddressPill(isSolo) {
    const tab = activeTab();
    const url = tab ? tab.url : "aero://nova-aba";
    const dom = domainOf(url);
    const isHttps = url.startsWith("https://");
    const isInternal = !url || url === "aero://nova-aba";
    const showFull = state.config.mostrar_endereco_completo;
    const blocked = tab ? tab.blocked_count || 0 : 0;

    const pill = document.createElement("div");
    pill.className = "address-pill" + (isSolo ? " solo" : "") + (state.address_focused ? " focused" : "");
    pill.id = "address-pill";

    const shieldBtn = document.createElement("button");
    shieldBtn.className = "pill-btn shield";
    shieldBtn.title = "Privacidade e bloqueio deste site";
    shieldBtn.setAttribute("aria-label", "Privacidade do site");
    shieldBtn.innerHTML = ICONS.shield + (blocked > 0 ? `<span class="shield-count">${blocked}</span>` : "");
    shieldBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      toggleOverlay("privacy");
    });

    const display = document.createElement("div");
    display.className = "address-display";
    if (isInternal) {
      display.innerHTML = `<span class="placeholder">Pesquisar ou digitar endereço</span>`;
    } else if (showFull) {
      display.innerHTML = `${isHttps ? ICONS.lock : ""}<span class="domain-text">${esc(url)}</span>`;
    } else {
      display.innerHTML = `${isHttps ? ICONS.lock : ""}<span class="domain-text">${esc(dom)}</span>`;
    }

    const input = document.createElement("input");
    input.className = "address-input";
    input.type = "text";
    input.setAttribute("aria-label", "Pesquisar ou digitar endereço");
    input.value = isInternal ? "" : url;
    input.placeholder = "Pesquisar ou digitar endereço";
    addressInputEl = input;

    input.addEventListener("input", () => {
      if (state.config.sugestoes_locais !== false) {
        send({ type: "suggest", query: input.value });
      }
    });
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        const val = input.value.trim();
        state.address_focused = false;
        state.overlay = "none";
        if (val) send({ type: "navigate", text: val });
        render();
        notifyLayout();
      } else if (e.key === "Escape") {
        e.preventDefault();
        state.address_focused = false;
        state.overlay = "none";
        render();
        notifyLayout();
      }
    });
    input.addEventListener("blur", () => {
      setTimeout(() => {
        if (state.address_focused && document.activeElement !== input) {
          state.address_focused = false;
          if (state.overlay === "suggestions") state.overlay = "none";
          renderToolbar();
          renderOverlays();
          notifyLayout();
        }
      }, 150);
    });

    const reloadBtn = document.createElement("button");
    reloadBtn.className = "pill-btn";
    reloadBtn.title = tab && tab.is_loading ? "Parar" : "Recarregar (Ctrl+R)";
    reloadBtn.setAttribute("aria-label", tab && tab.is_loading ? "Parar carregamento" : "Recarregar página");
    reloadBtn.innerHTML = tab && tab.is_loading ? ICONS.stop : ICONS.reload;
    reloadBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      send({ type: tab && tab.is_loading ? "stop" : "reload" });
    });

    pill.addEventListener("click", (e) => {
      if (e.target.closest("button")) return;
      focusAddress();
    });

    pill.append(shieldBtn, display, input, reloadBtn);
    return pill;
  }

  function isWebActive() {
    const at = activeTab();
    return !!(at && at.url && !at.url.startsWith("aero://") && at.url !== "about:blank");
  }

  function focusAddress() {
    state.address_focused = true;
    state.overlay = "none";
    state.suggestions = [];
    if (!isWebActive()) state.snapshot_url = "";
    renderToolbar();
    if (addressInputEl) {
      addressInputEl.focus();
      addressInputEl.select();
    }
    if (isWebActive()) {
      send({ type: "request_snapshot", target_overlay: "address" });
    }
    if (state.config.sugestoes_locais !== false) {
      send({ type: "suggest", query: "" });
    }
    renderOverlays();
    notifyLayout();
  }

  // ==================== TABS & DRAG REORDER ====================
  function makeTabChip(tab, idx) {
    const chip = document.createElement("div");
    chip.className = "tab-chip" +
      (tab.id === state.active_id ? " active-tab" : "") +
      (tab.pinned ? " pinned" : "") +
      (tab.state === "suspended" ? " sleeping" : "");
    chip.setAttribute("role", "tab");
    chip.setAttribute("aria-selected", tab.id === state.active_id ? "true" : "false");
    chip.setAttribute("tabindex", "0");
    chip.dataset.tabId = String(tab.id);
    chip.dataset.index = String(idx);
    chip.title = tab.title || domainOf(tab.url) || "Nova aba";

    const isInt = !tab.url || tab.url.startsWith("aero://");
    const fav = document.createElement("span");
    fav.className = "tab-favicon" + (isInt ? " internal" : "");
    if (isInt) {
      fav.innerHTML = ICONS.home;
    } else {
      fav.style.background = colorFor(domainOf(tab.url));
      fav.textContent = initialOf(tab.title, tab.url);
    }
    chip.appendChild(fav);

    if (!tab.pinned) {
      const ttl = document.createElement("span");
      ttl.className = "tab-title";
      ttl.textContent = tab.title || domainOf(tab.url) || "Nova aba";
      chip.appendChild(ttl);

      if (tab.state === "suspended") {
        const dot = document.createElement("span");
        dot.className = "tab-sleep-dot";
        dot.title = "Aba dormindo — clique para acordar";
        chip.appendChild(dot);
      }

      const cls = document.createElement("button");
      cls.className = "tab-close";
      cls.setAttribute("aria-label", "Fechar aba");
      cls.innerHTML = ICONS.close;
      cls.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "close_tab", id: tab.id });
      });
      chip.appendChild(cls);
    }

    chip.addEventListener("contextmenu", (e) => {
      e.preventDefault();
      e.stopPropagation();
      showCtxMenu(e.clientX, e.clientY, [
        { label: "Duplicar aba", action: () => send({ type: "duplicate_tab", id: tab.id }) },
        { label: tab.pinned ? "Desafixar aba" : "Fixar aba", action: () => send({ type: "toggle_pin", id: tab.id }) },
        { sep: true },
        { label: "Fechar aba", shortcut: "Ctrl+W", action: () => send({ type: "close_tab", id: tab.id }) },
        { label: "Reabrir aba fechada", shortcut: "Ctrl+Shift+T", action: () => send({ type: "reopen_closed" }) },
      ]);
    });

    // Drag to reorder com deslocamento suave dos vizinhos
    let startX = 0, dragging = false, targetIdx = idx;
    chip.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || e.target.closest(".tab-close")) return;
      startX = e.clientX;
      dragging = false;
      chip.setPointerCapture(e.pointerId);
      const siblings = Array.from(chip.parentElement.querySelectorAll(".tab-chip"));
      const width = chip.getBoundingClientRect().width + 5;

      const onMove = (ev) => {
        const dx = ev.clientX - startX;
        if (!dragging && Math.abs(dx) > 6) {
          dragging = true;
          chip.classList.add("dragging");
        }
        if (!dragging) return;
        chip.style.transform = `translateX(${dx}px)`;
        const shift = Math.round(dx / width);
        targetIdx = Math.max(0, Math.min(state.tabs.length - 1, idx + shift));
        siblings.forEach((sib, si) => {
          if (si === idx) return;
          if (idx < targetIdx && si > idx && si <= targetIdx) sib.style.transform = `translateX(${-width}px)`;
          else if (idx > targetIdx && si < idx && si >= targetIdx) sib.style.transform = `translateX(${width}px)`;
          else sib.style.transform = "";
        });
      };

      const onUp = () => {
        chip.releasePointerCapture(e.pointerId);
        chip.removeEventListener("pointermove", onMove);
        chip.removeEventListener("pointerup", onUp);
        siblings.forEach((sib) => { sib.style.transform = ""; sib.classList.remove("dragging"); });
        if (dragging && targetIdx !== idx) {
          send({ type: "reorder_tab", id: tab.id, to_index: targetIdx });
        } else {
          send({ type: "activate_tab", id: tab.id });
          if (state.overlay !== "none") {
            state.overlay = "none";
            renderOverlays();
            notifyLayout();
          }
        }
      };
      chip.addEventListener("pointermove", onMove);
      chip.addEventListener("pointerup", onUp);
    });

    return chip;
  }

  function renderToolbar() {
    const isSep = state.config.layout_abas === "separado";
    const prevInput = addressInputEl;
    const wasFocused = !!(state.address_focused && prevInput && document.activeElement === prevInput);
    const prevVal = prevInput ? prevInput.value : "";
    const prevSel = wasFocused ? prevInput.selectionStart : null;
    el("chrome").classList.toggle("separate", isSep);
    const compact = el("compact-strip");
    const sep = el("separate-strip");
    compact.innerHTML = "";
    sep.innerHTML = "";

    const tab = activeTab();
    el("btn-back").disabled = !(tab && tab.can_go_back);
    el("btn-forward").disabled = !(tab && tab.can_go_forward);
    el("btn-sidebar").classList.toggle("active", state.sidebar_open);
    el("btn-overview").classList.toggle("active", state.overlay === "overview");

    if (isSep) {
      compact.appendChild(buildAddressPill(true));
      state.tabs.forEach((t, i) => sep.appendChild(makeTabChip(t, i)));
    } else if (state.tabs.length <= 1) {
      compact.appendChild(buildAddressPill(true));
    } else {
      state.tabs.forEach((t, i) => {
        if (t.id === state.active_id) {
          compact.appendChild(buildAddressPill(false));
        } else {
          compact.appendChild(makeTabChip(t, i));
          const next = state.tabs[i + 1];
          if (next && next.id !== state.active_id) {
            const d = document.createElement("span");
            d.className = "tab-sep";
            compact.appendChild(d);
          }
        }
      });
    }
    if (wasFocused && addressInputEl) {
      addressInputEl.value = prevVal;
      addressInputEl.focus();
      if (prevSel != null) {
        try { addressInputEl.setSelectionRange(prevSel, prevSel); } catch {}
      }
    }
  }

  // ==================== SIDEBAR ====================
  function renderSidebar() {
    el("sidebar").classList.toggle("closed", !state.sidebar_open);
    el("bdg-fav").textContent = String(state.store.bookmarks.length);
    el("bdg-read").textContent = String(state.store.reading_list.filter((r) => !r.read).length);
    el("bdg-groups").textContent = String(state.groups.length);

    document.querySelectorAll(".sidebar-nav .nav-item[data-sb]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.sb === state.sidebar_section);
    });

    const body = el("sidebar-body");
    const s = state.sidebar_section;
    if (s === "favoritos") {
      const items = state.store.bookmarks.filter((b) =>
        !state.sidebar_search || b.title.toLowerCase().includes(state.sidebar_search) || b.url.toLowerCase().includes(state.sidebar_search)
      );
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Favoritos</h3><div style="display:flex;gap:6px;">${state.private_mode ? "" : `<button class="small-btn" id="sb-import-fav" title="Importar favoritos de HTML ou JSON">Importar</button>`}<button class="small-btn" id="sb-add-fav">+ Adicionar</button></div></div>
        <input class="sb-search" id="sb-q" placeholder="Filtrar favoritos..." value="${esc(state.sidebar_search)}">
        ${items.length ? `<div class="sb-list">${items.map((b) => `
          <div class="sb-row" data-url="${esc(b.url)}" data-fav-id="${b.id}">
            <span class="tab-favicon" style="background:${esc(b.color)}">${esc(initialOf(b.title, b.url))}</span>
            <div class="sb-row-main"><div class="sb-row-title">${esc(b.title)}</div><div class="sb-row-sub">${esc(domainOf(b.url))}</div></div>
            <button class="sb-row-action" data-del-fav="${b.id}" title="Remover" aria-label="Remover favorito">${ICONS.trash}</button>
          </div>`).join("")}</div>` : `
          <div class="sb-empty">${ICONS.star}<br>Nenhum favorito salvo ainda.<br>Use “+ Adicionar” para guardar esta página${state.private_mode ? "." : " ou “Importar” para trazer favoritos em HTML/JSON."}</div>`}`;
      bindSbSearch();
      el("sb-add-fav")?.addEventListener("click", openAddFavoriteModal);
      el("sb-import-fav")?.addEventListener("click", () => send({ type: "import_favorites" }));
      body.querySelectorAll("[data-url]").forEach((r) => r.addEventListener("click", (e) => {
        if (e.target.closest("[data-del-fav]")) return;
        send({ type: "navigate", text: r.dataset.url });
      }));
      body.querySelectorAll("[data-fav-id]").forEach((r) => {
        r.addEventListener("contextmenu", (e) => {
          e.preventDefault();
          const b = state.store.bookmarks.find((x) => x.id === Number(r.dataset.favId));
          if (!b) return;
          showCtxMenu(e.clientX, e.clientY, [
            { label: "Abrir", action: () => send({ type: "navigate", text: b.url }) },
            { label: "Editar favorito…", action: () => openEditFavoriteModal(b) },
            { sep: true },
            { label: "Remover", action: () => send({ type: "remove_bookmark", id: b.id }) },
          ]);
        });
      });
      body.querySelectorAll("[data-del-fav]").forEach((btn) => btn.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "remove_bookmark", id: Number(btn.dataset.delFav) });
      }));
    } else if (s === "leitura") {
      const items = state.store.reading_list.filter((r) => state.reading_filter === "todos" || !r.read);
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Lista de Leitura</h3><button class="small-btn" id="sb-add-read">+ Salvar</button></div>
        <div class="segmented" style="margin-bottom:10px;width:100%;">
          <button class="seg-btn ${state.reading_filter === "todos" ? "active" : ""}" style="flex:1" data-rf="todos">Todos</button>
          <button class="seg-btn ${state.reading_filter === "nao-lidos" ? "active" : ""}" style="flex:1" data-rf="nao-lidos">Não lidos</button>
        </div>
        ${items.length ? `<div class="sb-list">${items.map((r) => `
          <div class="sb-row" data-url="${esc(r.url)}">
            <span class="tab-favicon internal">${ICONS.glasses}</span>
            <div class="sb-row-main"><div class="sb-row-title">${esc(r.title)}</div><div class="sb-row-sub">${esc(domainOf(r.url))}</div></div>
            <button class="sb-row-action" data-toggle-read="${esc(r.url)}" title="Remover">${ICONS.trash}</button>
          </div>`).join("")}</div>` : `
          <div class="sb-empty">${ICONS.glasses}<br>Salve artigos para ler com calma depois.</div>`}`;
      el("sb-add-read")?.addEventListener("click", () => {
        const at = activeTab();
        if (!at || !at.url || at.url.startsWith("aero://")) { showToast("Abra uma página web para salvar."); return; }
        send({ type: "toggle_reading", title: at.title, url: at.url });
      });
      body.querySelectorAll("[data-rf]").forEach((b) => b.addEventListener("click", () => { state.reading_filter = b.dataset.rf; renderSidebar(); }));
      body.querySelectorAll("[data-url]").forEach((r) => r.addEventListener("click", (e) => {
        if (e.target.closest("[data-toggle-read]")) return;
        send({ type: "navigate", text: r.dataset.url });
      }));
      body.querySelectorAll("[data-toggle-read]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "toggle_reading", title: "", url: b.dataset.toggleRead });
      }));
    } else if (s === "historico") {
      const items = state.store.history.filter((h) =>
        !state.sidebar_search || h.title.toLowerCase().includes(state.sidebar_search) || h.url.toLowerCase().includes(state.sidebar_search)
      );
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Histórico</h3><button class="small-btn" id="sb-clear-hist">Limpar</button></div>
        <input class="sb-search" id="sb-q" placeholder="Pesquisar histórico..." value="${esc(state.sidebar_search)}">
        ${items.length ? `<div class="sb-list">${items.map((h) => `
          <div class="sb-row" data-url="${esc(h.url)}">
            <span class="tab-favicon" style="background:${colorFor(domainOf(h.url))}">${esc(initialOf(h.title, h.url))}</span>
            <div class="sb-row-main"><div class="sb-row-title">${esc(h.title)}</div><div class="sb-row-sub">${esc(domainOf(h.url))} · ${h.visit_count}×</div></div>
          </div>`).join("")}</div>` : `
          <div class="sb-empty">${ICONS.clock}<br>Seu histórico fica apenas neste computador.</div>`}`;
      bindSbSearch();
      el("sb-clear-hist")?.addEventListener("click", () => send({ type: "clear_history" }));
      body.querySelectorAll("[data-url]").forEach((r) => r.addEventListener("click", () => send({ type: "navigate", text: r.dataset.url })));
    } else if (s === "grupos") {
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Grupos de Abas</h3><button class="small-btn" id="sb-add-group">+ Novo</button></div>
        <div class="sb-list">
          <div class="sb-row ${state.active_group_id === null ? "active" : ""}" data-group="none">
            <span class="tab-favicon internal">${ICONS.layers}</span>
            <div class="sb-row-main"><div class="sb-row-title">Abas principais</div><div class="sb-row-sub">Grupo padrão local</div></div>
          </div>
          ${state.groups.map((g) => `
            <div class="sb-row" data-group="${g.id}">
              <span class="tab-favicon" style="background:${esc(g.cor)}">${esc(g.nome[0] || "G")}</span>
              <div class="sb-row-main"><div class="sb-row-title">${esc(g.nome)}</div></div>
              <button class="sb-row-action" data-del-group="${g.id}" title="Excluir grupo">${ICONS.trash}</button>
            </div>`).join("")}
        </div>
        <p style="font-size:11px;color:var(--text-3);margin-top:14px;line-height:1.45;">
          Abas compartilhadas / em outros dispositivos não são exibidas porque o Aero não usa nuvem nem sincronização.
        </p>`;
      el("sb-add-group")?.addEventListener("click", openCreateGroupModal);
      body.querySelectorAll("[data-group]").forEach((r) => r.addEventListener("click", (e) => {
        if (e.target.closest("[data-del-group]")) return;
        send({ type: "switch_group", id: r.dataset.group === "none" ? null : Number(r.dataset.group) });
      }));
      body.querySelectorAll("[data-del-group]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "delete_group", id: Number(b.dataset.delGroup) });
      }));
    } else if (s === "privacidade") {
      const total = state.store.privacy_stats.reduce((a, b) => a + b.blocked_trackers, 0);
      const max = Math.max(1, ...state.store.privacy_stats.map((x) => x.blocked_trackers));
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Privacidade</h3></div>
        <div class="group-card" style="padding:14px;margin-bottom:14px;">
          <div style="font-size:28px;font-weight:700;font-variant-numeric:tabular-nums;">${total}</div>
          <div style="font-size:12px;color:var(--text-2);margin-top:2px;">rastreadores bloqueados localmente pelo motor adblock (lista offline embutida)</div>
        </div>
        ${state.store.privacy_stats.length ? state.store.privacy_stats.map((st) => `
          <div class="privacy-bar-row">
            <div class="privacy-bar-top"><span>${esc(st.domain)}</span><strong>${st.blocked_trackers}</strong></div>
            <div class="privacy-bar-track"><div class="privacy-bar-fill" style="width:${(st.blocked_trackers / max) * 100}%"></div></div>
          </div>`).join("") : `
          <div class="sb-empty">${ICONS.shield}<br>Nenhum rastreador registrado ainda.<br>Zero dados saem deste computador.</div>`}`;
    } else if (s === "downloads") {
      const items = state.store.downloads;
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Downloads</h3></div>
        ${items.length ? `<div class="sb-list">${items.map((d) => `
          <div class="sb-row dl-row">
            <span class="tab-favicon internal">${ICONS.download}</span>
            <div class="sb-row-main">
              <div class="sb-row-title">${esc(d.filename)}</div>
              <div class="sb-row-sub">${esc(downloadStateLabel(d))}</div>
              ${(d.state === "em-andamento" || d.state === "pausado") ? `<div class="privacy-bar-track" style="margin-top:5px;"><div class="privacy-bar-fill" style="width:${downloadPct(d)}%"></div></div>` : ""}
            </div>
            ${(d.state === "em-andamento" || d.state === "pausado") ? `
              <div class="dl-acts">
              ${d.state === "em-andamento"
                ? `<button class="small-btn" data-dl-act="pausar" data-dl-id="${d.id}" title="Pausar download">Pausar</button>`
                : `<button class="small-btn" data-dl-act="retomar" data-dl-id="${d.id}" title="Retomar download">Retomar</button>`}
              <button class="small-btn" data-dl-act="cancelar" data-dl-id="${d.id}" title="Cancelar download">Cancelar</button>
              </div>` : ""}
            ${d.state === "concluido" && d.path ? `
              <div class="dl-acts">
              <button class="small-btn" data-dl-open="${esc(d.path)}" title="Abrir arquivo">Abrir</button>
              <button class="small-btn" data-dl-reveal="${esc(d.path)}" title="Mostrar na pasta">Pasta</button>
              </div>` : ""}
          </div>`).join("")}</div>` : `
          <div class="sb-empty">${ICONS.download}<br>Nenhum download registrado ainda.<br>Arquivos baixados aparecem aqui e em Downloads → painel flutuante.</div>`}`;
      body.querySelectorAll("[data-dl-act]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "download_action", id: Number(b.dataset.dlId), action: b.dataset.dlAct });
      }));
      body.querySelectorAll("[data-dl-open]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "open_download", path: b.dataset.dlOpen, reveal: false });
      }));
      body.querySelectorAll("[data-dl-reveal]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "open_download", path: b.dataset.dlReveal, reveal: true });
      }));
    } else if (s === "senhas") {
      const items = state.vault || [];
      const revealed = state.vault_revealed || {};
      body.innerHTML = `
        <div class="sb-header"><h3 class="sb-title">Senhas</h3>${state.private_mode ? "" : `<button class="small-btn" id="sb-add-pass">+ Adicionar</button>`}</div>
        ${state.private_mode ? `
          <div class="sb-empty">${ICONS.key}<br><strong>Janela privada</strong><br><br>O cofre de senhas não é usado em janela privada: nada é salvo nem preenchido aqui.</div>` :
        items.length ? `<div class="sb-list">${items.map((v) => `
          <div class="sb-row" style="align-items:flex-start;flex-wrap:wrap;">
            <span class="tab-favicon" style="background:${colorFor(v.domain)}">${esc((v.domain || "?").replace(/^www\./, "").slice(0, 1).toUpperCase() || "?")}</span>
            <div class="sb-row-main" style="flex:1;min-width:0;">
              <div class="sb-row-title">${esc(v.domain)}</div>
              <div class="sb-row-sub">${esc(v.usuario || "sem usuário")}</div>
              ${revealed[v.id] !== undefined ? `<input class="mac-input" type="text" readonly value="${esc(revealed[v.id])}" aria-label="Senha revelada temporariamente" style="margin-top:6px;width:100%;font-size:12px;font-family:Consolas,monospace;">` : ""}
            </div>
            <button class="sb-row-action" data-vault-reveal="${v.id}" title="Mostrar senha (confirmação do Windows)" aria-label="Mostrar senha">${ICONS.key}</button>
            <button class="sb-row-action" data-vault-copy="${v.id}" title="Copiar senha (confirmação do Windows)" aria-label="Copiar senha">${ICONS.edit}</button>
            <button class="sb-row-action" data-vault-del="${v.id}" title="Excluir senha do cofre" aria-label="Excluir senha">${ICONS.trash}</button>
          </div>`).join("")}</div>` : `
          <div class="sb-empty">${ICONS.key}<br><strong>Cofre local protegido</strong><br><br>Nenhuma senha salva ainda. Use “+ Adicionar” ou ative “Oferecer salvar senhas após login”. As senhas são cifradas com Windows DPAPI e revelar ou copiar exige confirmação do Windows Hello (ou senha do Windows).</div>`}
        ${state.private_mode ? "" : `<p style="font-size:11px;color:var(--text-3);margin-top:14px;line-height:1.45;">Preenchimento automático só acontece em HTTPS, no domínio exato e sem erro de certificado. O Aero nunca mostra a senha sem confirmação.</p>`}`;
      el("sb-add-pass")?.addEventListener("click", openAddPasswordModal);
      body.querySelectorAll("[data-vault-reveal]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "vault_reveal", id: Number(b.dataset.vaultReveal) });
      }));
      body.querySelectorAll("[data-vault-copy]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "vault_copy", id: Number(b.dataset.vaultCopy) });
      }));
      body.querySelectorAll("[data-vault-del]").forEach((b) => b.addEventListener("click", (e) => {
        e.stopPropagation();
        const item = (state.vault || []).find((x) => x.id === Number(b.dataset.vaultDel));
        openModal({
          title: "Excluir senha do cofre?",
          desc: `A senha salva para ${item ? item.domain : "este site"} será apagada deste computador. Não é possível desfazer.`,
          okLabel: "Excluir",
          onOk: () => send({ type: "vault_delete", id: Number(b.dataset.vaultDel) }),
        });
      }));
    }
  }

  function bindSbSearch() {
    el("sb-q")?.addEventListener("input", (e) => {
      state.sidebar_search = e.target.value.toLowerCase();
      renderSidebar();
      const q = el("sb-q");
      if (q) { q.focus(); q.setSelectionRange(q.value.length, q.value.length); }
    });
  }

  // ==================== START PAGE ====================
  function renderStartPage() {
    const sp = el("start-page");
    const at = activeTab();
    const show = (!at || !at.url || at.url === "aero://nova-aba") && state.overlay !== "settings" && state.overlay !== "overview" && !state.error_state;
    sp.classList.toggle("show", show);
    if (!show) return;

    const wp = state.config.papel_parede_nova_aba || "aero-brisa";
    sp.className = "start-page show";
    sp.style.backgroundImage = "";
    if (wp.startsWith("custom:")) {
      const [, file, ver] = wp.split(":");
      sp.style.backgroundImage = `url("http://aero-shell.localhost/wallpaper?f=${encodeURIComponent(file || "")}&v=${encodeURIComponent(ver || "0")}")`;
      sp.style.backgroundSize = "cover";
      sp.style.backgroundPosition = "center";
      sp.classList.add("wp-custom");
    } else if (wp.startsWith("data:")) {
      sp.style.backgroundImage = `url("${wp}")`;
      sp.style.backgroundSize = "cover";
      sp.style.backgroundPosition = "center";
      sp.classList.add("wp-custom");
    } else {
      sp.classList.add("wp-" + wp);
    }

    const sec = state.config.secoes_nova_aba || {};
    const inner = el("start-inner");
    const parts = [];

    if (state.private_mode) {
      parts.push(`
        <div class="private-hero">
          ${ICONS.shield}
          <div>
            <h2>Navegação Privada</h2>
            <p>O Aero não salva histórico, cookies persistentes, cache nem senhas desta janela. Ao fechá-la, o perfil temporário é apagado.</p>
          </div>
        </div>`);
    }

    if (sec.favoritos !== false) {
      const tiles = state.store.bookmarks.map((b) => `
        <div class="fav-tile" data-open="${esc(b.url)}" role="button" tabindex="0">
          <div class="fav-squircle" style="background:${esc(b.color)}">${esc(initialOf(b.title, b.url))}</div>
          <span class="fav-label">${esc(b.title)}</span>
          <button class="fav-del" data-del-fav="${b.id}" title="Remover favorito">${ICONS.close}</button>
        </div>`).join("");
      parts.push(`
        <div class="sp-section">
          <h3>Favoritos</h3>
          <div class="fav-grid">
            ${tiles}
            <div class="fav-tile" id="sp-add-fav" role="button" tabindex="0" aria-label="Adicionar favorito">
              <div class="fav-squircle add-tile">${ICONS.plus}</div>
              <span class="fav-label">Adicionar</span>
            </div>
          </div>
        </div>`);
    }

    if (sec.visitados_frequencia !== false && state.store.history.length > 0) {
      const top = [...state.store.history].sort((a, b) => b.visit_count - a.visit_count).slice(0, 6);
      parts.push(`
        <div class="sp-section">
          <h3>Visitados com frequência</h3>
          <div class="sp-card-grid">
            ${top.map((h) => `
              <button class="sp-card" data-open="${esc(h.url)}">
                <div style="display:flex;align-items:center;gap:10px;">
                  <span class="tab-favicon" style="width:28px;height:28px;border-radius:8px;font-size:12px;background:${colorFor(domainOf(h.url))}">${esc(initialOf(h.title, h.url))}</span>
                  <div style="min-width:0;">
                    <div class="sb-row-title">${esc(h.title)}</div>
                    <div class="sb-row-sub">${esc(domainOf(h.url))}</div>
                  </div>
                </div>
              </button>`).join("")}
          </div>
        </div>`);
    }

    if (sec.lista_leitura !== false && state.store.reading_list.length > 0) {
      parts.push(`
        <div class="sp-section">
          <h3>Lista de Leitura</h3>
          <div class="sp-card-grid">
            ${state.store.reading_list.slice(0, 4).map((r) => `
              <button class="sp-card" data-open="${esc(r.url)}">
                <div class="sb-row-title">${esc(r.title)}</div>
                <div class="sb-row-sub">${esc(domainOf(r.url))}</div>
              </button>`).join("")}
          </div>
        </div>`);
    }

    if (sec.relatorio_privacidade !== false) {
      const total = state.store.privacy_stats.reduce((a, b) => a + b.blocked_trackers, 0);
      parts.push(`
        <div class="sp-section">
          <h3>Relatório de Privacidade</h3>
          <div class="privacy-summary-card">
            <div class="privacy-shield-circle">${ICONS.shield}</div>
            <div class="privacy-big-num">${total}</div>
            <div style="flex:1;">
              <div style="font-size:13.5px;font-weight:600;">Rastreadores bloqueados neste PC</div>
              <div style="font-size:12px;color:var(--text-2);margin-top:2px;">Proteção ligada de fábrica · Sem conta · Zero telemetria</div>
            </div>
            <button class="small-btn" id="sp-open-priv-report">Detalhes</button>
          </div>
        </div>`);
    }

    if (sec.abas_recentes !== false && state.recently_closed.length > 0) {
      parts.push(`
        <div class="sp-section">
          <h3>Abas recentes</h3>
          <div class="sp-card-grid">
            ${state.recently_closed.slice(0, 4).map((t) => `
              <button class="sp-card" data-open="${esc(t.url)}">
                <div class="sb-row-title">${esc(t.title)}</div>
                <div class="sb-row-sub">${esc(domainOf(t.url))}</div>
              </button>`).join("")}
          </div>
        </div>`);
    }

    inner.innerHTML = parts.join("");
    el("sp-add-fav")?.addEventListener("click", openAddFavoriteModal);
    el("sp-open-priv-report")?.addEventListener("click", () => {
      state.sidebar_open = true;
      state.sidebar_section = "privacidade";
      render();
      notifyLayout();
    });
    inner.querySelectorAll("[data-open]").forEach((tile) => {
      tile.addEventListener("click", (e) => {
        if (e.target.closest("[data-del-fav]")) return;
        send({ type: "navigate", text: tile.dataset.open });
      });
    });
    inner.querySelectorAll("[data-del-fav]").forEach((b) => b.addEventListener("click", (e) => {
      e.stopPropagation();
      send({ type: "remove_bookmark", id: Number(b.dataset.delFav) });
    }));
  }

  // ==================== SETTINGS (10 SEÇÕES SAFARI SEQUOIA) ====================
  const SETTINGS_SECTIONS = [
    ["geral", "Geral", ICONS.gear],
    ["abas", "Abas", ICONS.layers],
    ["autopreenchimento", "Preenchimento", ICONS.edit],
    ["senhas", "Senhas", ICONS.key],
    ["busca", "Busca", ICONS.search],
    ["seguranca", "Segurança", ICONS.lock],
    ["privacidade", "Privacidade", ICONS.shield],
    ["sites", "Sites", ICONS.globe],
    ["extensoes", "Extensões", ICONS.puzzle],
    ["avancado", "Avançado", ICONS.sliders],
  ];

  const sw = (key, val, label, desc) => `
    <div class="group-row">
      <div><div class="group-row-label">${label}</div>${desc ? `<div class="group-row-desc">${desc}</div>` : ""}</div>
      <button class="mac-switch" role="switch" aria-label="${esc(label)}" aria-checked="${val ? "true" : "false"}" data-cfg-bool="${key}"></button>
    </div>`;

  function sitePermissionsHtml() {
    const list = (state.store.site_permissions || []).slice().sort((a, b) => a.domain.localeCompare(b.domain));
    if (!list.length) {
      return `<div class="group-card"><div class="group-row"><div class="group-row-desc">Nenhum site com permissão ou zoom salvo. Quando você escolher “Lembrar para este site”, ele aparece aqui.</div></div></div>`;
    }
    return list.map((p) => `
      <div class="group-card">
        <div class="group-row">
          <div><div class="group-row-label">${esc(p.domain)}</div><div class="group-row-desc">Zoom ${p.zoom_pct || 100}%</div></div>
          <button class="small-btn" data-sp-remove="${esc(p.domain)}" aria-label="Redefinir permissões de ${esc(p.domain)}">Redefinir</button>
        </div>
        ${Object.keys(PERM_LABELS).map((k) => `
          <div class="group-row">
            <label class="group-row-label" for="sp-${esc(p.domain)}-${k}">${PERM_LABELS[k]}</label>
            <select class="mac-select" id="sp-${esc(p.domain)}-${k}" data-sp-domain="${esc(p.domain)}" data-sp-kind="${k}">
              ${PERM_VALUES.map(([v, l]) => `<option value="${v}" ${p[k] === v ? "selected" : ""}>${l}</option>`).join("")}
            </select>
          </div>`).join("")}
      </div>`).join("");
  }

  function renderSettings() {
    const ov = el("settings-overlay");
    ov.classList.toggle("show", state.overlay === "settings");
    if (state.overlay !== "settings") return;

    el("settings-nav").innerHTML = `<div class="settings-nav-title">Configurações</div>` +
      SETTINGS_SECTIONS.map(([id, label, icon]) => `
        <button class="nav-item ${state.settings_section === id ? "active" : ""}" data-ss="${id}">
          ${icon}<span>${label}</span>
        </button>`).join("");
    el("settings-nav").querySelectorAll("[data-ss]").forEach((b) => {
      b.addEventListener("click", () => { state.settings_section = b.dataset.ss; renderSettings(); });
    });

    const sec = state.settings_section;
    const found = SETTINGS_SECTIONS.find((x) => x[0] === sec);
    el("settings-title").textContent = found ? found[1] : "Geral";
    const c = state.config;
    const box = el("settings-content");

    if (sec === "geral") {
      const folder = (c.pasta_downloads || "").trim();
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Ao iniciar o Aero</div><div class="group-row-desc">Escolha o que aparece quando você abre o navegador</div></div>
            <select class="mac-select" data-cfg-str="abrir_ao_iniciar">
              <option value="sessao-anterior" ${c.abrir_ao_iniciar === "sessao-anterior" ? "selected" : ""}>Restaurar sessão anterior</option>
              <option value="nova-aba" ${c.abrir_ao_iniciar === "nova-aba" ? "selected" : ""}>Página inicial</option>
              <option value="pagina-inicial" ${c.abrir_ao_iniciar === "pagina-inicial" ? "selected" : ""}>Página configurada</option>
            </select>
          </div>
          <div class="group-row">
            <div><div class="group-row-label">Página inicial</div></div>
            <input class="mac-input wide" type="text" data-cfg-str="pagina_inicial" value="${esc(c.pagina_inicial)}">
          </div>
          <div class="group-row">
            <div><div class="group-row-label">Novas abas abrem</div></div>
            <select class="mac-select" data-cfg-str="nova_aba_abre">
              <option value="nova-aba" ${c.nova_aba_abre === "nova-aba" ? "selected" : ""}>Página inicial do Aero</option>
              <option value="vazia" ${c.nova_aba_abre === "vazia" ? "selected" : ""}>Página vazia</option>
            </select>
          </div>
        </div>
        <div class="group-card">
          <div class="group-row">
            <div style="min-width:0;">
              <div class="group-row-label">Pasta de downloads</div>
              <div class="group-row-desc" style="word-break:break-all;">${folder ? esc(folder) : "Pasta padrão do Windows (Downloads da sua conta)"}</div>
            </div>
            <div style="display:flex;gap:6px;flex:none;">
              ${folder ? `<button class="small-btn" id="cfg-dl-default" title="Voltar à pasta padrão do Windows">Padrão</button>` : ""}
              <button class="small-btn" id="cfg-dl-folder">Escolher pasta…</button>
            </div>
          </div>
          ${sw("perguntar_onde_salvar", c.perguntar_onde_salvar, "Perguntar onde salvar downloads", "Abre o seletor do Windows antes de baixar cada arquivo")}
          ${sw("limpar_downloads_ao_fechar", c.limpar_downloads_ao_fechar, "Limpar lista de downloads ao fechar", "Não apaga os arquivos do computador")}
        </div>`;
      el("cfg-dl-folder")?.addEventListener("click", () => send({ type: "choose_download_folder" }));
      el("cfg-dl-default")?.addEventListener("click", () => send({ type: "update_config", patch: { pasta_downloads: "" } }));
    } else if (sec === "abas") {
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Layout da barra de abas</div><div class="group-row-desc">Compacto integra abas e endereço no estilo Safari Sequoia</div></div>
            <div class="segmented">
              <button class="seg-btn ${c.layout_abas !== "separado" ? "active" : ""}" data-cfg-seg="layout_abas" data-val="compacto">Compacto</button>
              <button class="seg-btn ${c.layout_abas === "separado" ? "active" : ""}" data-cfg-seg="layout_abas" data-val="separado">Separado</button>
            </div>
          </div>
        </div>
        <div class="group-card">
          ${sw("suspensao_ativa", c.suspensao_ativa, "Suspender abas inativas automaticamente", "Libera memória colocando abas paradas para dormir (TrySuspend/Resume + alvo de memória baixo do WebView2; respeita abas fixadas, exceções, áudio e downloads)")}
          <div class="group-row">
            <div><div class="group-row-label">Tempo para dormir</div></div>
            <select class="mac-select" data-cfg-num="suspensao_minutos">
              <option value="2" ${c.suspensao_minutos === 2 ? "selected" : ""}>2 minutos</option>
              <option value="5" ${c.suspensao_minutos === 5 ? "selected" : ""}>5 minutos (recomendado)</option>
              <option value="15" ${c.suspensao_minutos === 15 ? "selected" : ""}>15 minutos</option>
              <option value="30" ${c.suspensao_minutos === 30 ? "selected" : ""}>30 minutos</option>
            </select>
          </div>
          ${sw("suspender_fixadas", c.suspender_fixadas, "Permitir suspender abas fixadas", "Desligado por padrão para manter apps essenciais ativos")}
        </div>`;
    } else if (sec === "autopreenchimento") {
      box.innerHTML = `
        <div class="group-card">
          ${sw("preencher_senhas_auto", c.preencher_senhas_auto, "Nomes de usuário e senhas", "Somente HTTPS, no domínio exato, sem erro de certificado e nunca em janela privada")}
        </div>
        <p style="font-size:12px;color:var(--text-3);margin:0;">O preenchimento usa o cofre local cifrado com Windows DPAPI. Cartões de crédito e contatos ficam fora até que haja cofre dedicado implementado — o Aero não finge suporte inexistente.</p>`;
    } else if (sec === "senhas") {
      box.innerHTML = `
        <div class="group-card">
          ${sw("salvar_senhas_ativo", c.salvar_senhas_ativo, "Oferecer salvar senhas após login", "Depois de enviar um formulário de login em HTTPS, o Aero pergunta se quer guardar no cofre local")}
          <div class="group-row">
            <div><div class="group-row-label">Cofre local protegido</div><div class="group-row-desc">Senhas cifradas com Windows DPAPI. Mostrar ou copiar exige confirmação do Windows Hello (ou senha do Windows). Nunca em janela privada.</div></div>
            <button class="small-btn" id="cfg-open-vault">Abrir Senhas</button>
          </div>
        </div>
        <p style="font-size:12px;color:var(--text-3);margin:0;">O cofre fica na barra lateral em <strong>Senhas</strong>. Preenchimento automático e salvamento só funcionam em HTTPS, no domínio exato e sem erro de certificado.</p>`;
      el("cfg-open-vault")?.addEventListener("click", () => {
        state.overlay = "none";
        state.sidebar_open = true;
        state.sidebar_section = "senhas";
        render();
        notifyLayout();
      });
    } else if (sec === "busca") {
      const me = (c.motor_busca && c.motor_busca.nome) || "DuckDuckGo";
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Motor de busca padrão</div><div class="group-row-desc">Sua digitação nunca é enviada para servidores enquanto digita</div></div>
            <select class="mac-select" id="cfg-search-preset">
              <option value="DuckDuckGo" ${me === "DuckDuckGo" ? "selected" : ""}>DuckDuckGo</option>
              <option value="Google" ${me === "Google" ? "selected" : ""}>Google</option>
              <option value="Brave Search" ${me === "Brave Search" ? "selected" : ""}>Brave Search</option>
              <option value="Bing" ${me === "Bing" ? "selected" : ""}>Bing</option>
            </select>
          </div>
          ${sw("sugestoes_locais", c.sugestoes_locais, "Sugestões locais de favoritos e histórico", "Zero requisições de rede ao digitar na barra")}
        </div>`;
      el("cfg-search-preset")?.addEventListener("change", (e) => {
        const map = {
          "DuckDuckGo": "https://duckduckgo.com/?q=%s",
          "Google": "https://www.google.com/search?q=%s",
          "Brave Search": "https://search.brave.com/search?q=%s",
          "Bing": "https://www.bing.com/search?q=%s",
        };
        send({ type: "update_config", patch: { motor_busca: { nome: e.target.value, modelo_url: map[e.target.value] } } });
      });
    } else if (sec === "seguranca") {
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Confirmar protocolos externos</div><div class="group-row-desc">mailto:, tel: e apps do Windows sempre pedem confirmação. Protocolos usados em ataques (ms-msdt:, search-ms:, file: …) são bloqueados.</div></div>
            <strong style="color:var(--green);font-size:12px;">Sempre ativo</strong>
          </div>
          <div class="group-row">
            <div><div class="group-row-label">Certificados HTTPS inválidos</div><div class="group-row-desc">Página bloqueada com aviso em português. Continuar só com clique explícito, vale até fechar o Aero e nunca preenche senha. Certificado revogado não pode ser ignorado.</div></div>
            <strong style="color:var(--green);font-size:12px;">Sempre ativo</strong>
          </div>
          <div class="group-row">
            <div><div class="group-row-label">Senhas e formulários do WebView2</div><div class="group-row-desc">Desligados. Senhas ficam só no cofre do Aero (Windows DPAPI).</div></div>
            <strong style="color:var(--green);font-size:12px;">Desligado</strong>
          </div>
        </div>`;
    } else if (sec === "privacidade") {
      box.innerHTML = `
        <div class="group-card">
          ${sw("bloqueio_ativo", c.bloqueio_ativo, "Bloqueio de anúncios e rastreadores", "Ligado de fábrica, com motor adblock-rust real e lista offline embutida (bloqueio de rede + cosmético)")}
          ${sw("bloquear_cookies_terceiros", c.bloquear_cookies_terceiros, "Limitar rastreamento entre sites", "Aplica proteção padrão dentro do suportado pelo WebView2")}
        </div>
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Histórico local</div><div class="group-row-desc">Apagar todas as visitas salvas neste computador</div></div>
            <button class="small-btn" id="cfg-clear-hist">Limpar histórico</button>
          </div>
        </div>`;
      el("cfg-clear-hist")?.addEventListener("click", () => send({ type: "clear_history" }));
    } else if (sec === "sites") {
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Zoom padrão de páginas</div></div>
            <select class="mac-select" data-cfg-num="zoom_padrao_pct">
              ${[80, 90, 100, 110, 125, 150].map((z) => `<option value="${z}" ${c.zoom_padrao_pct === z ? "selected" : ""}>${z}%</option>`).join("")}
            </select>
          </div>
          <div class="group-row">
            <div><div class="group-row-label">Permissões de sites</div><div class="group-row-desc">Câmera, microfone, localização e notificações perguntam antes. Reprodução automática fica bloqueada. Nada é liberado sem você.</div></div>
          </div>
        </div>
        ${sitePermissionsHtml()}`;
      box.querySelectorAll("[data-sp-domain]").forEach((sel) => {
        sel.addEventListener("change", () => send({ type: "set_site_permission", domain: sel.dataset.spDomain, kind: sel.dataset.spKind, value: sel.value }));
      });
      box.querySelectorAll("[data-sp-remove]").forEach((b) => {
        b.addEventListener("click", () => send({ type: "remove_site_permission", domain: b.dataset.spRemove }));
      });
    } else if (sec === "extensoes") {
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div>
              <div class="group-row-label">Extensões da Chrome Web Store não suportadas</div>
              <div class="group-row-desc">Nesta entrega o Aero foca em leveza extrema, bloqueio nativo e privacidade sem suporte a extensões externas.</div>
            </div>
          </div>
        </div>`;
    } else if (sec === "avancado") {
      box.innerHTML = `
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Tema da interface</div><div class="group-row-desc">Troca imediata sem reiniciar o Aero</div></div>
            <div class="segmented">
              <button class="seg-btn ${c.tema === "sistema" ? "active" : ""}" data-cfg-seg="tema" data-val="sistema">Sistema</button>
              <button class="seg-btn ${c.tema === "claro" ? "active" : ""}" data-cfg-seg="tema" data-val="claro">Claro</button>
              <button class="seg-btn ${c.tema === "escuro" ? "active" : ""}" data-cfg-seg="tema" data-val="escuro">Escuro</button>
            </div>
          </div>
          ${sw("efeito_translucido", c.efeito_translucido, "Superfícies translúcidas e desfoque", "Desligue se quiser contraste máximo ou economia extra de GPU")}
          ${sw("movimento_reduzido", c.movimento_reduzido, "Reduzir movimento", "Remove transições deslizantes e animações de reordenação")}
          ${sw("mostrar_endereco_completo", c.mostrar_endereco_completo, "Mostrar endereço completo na barra", "Exibe a URL inteira em vez de destacar apenas o domínio")}
          <div class="group-row">
            <div><div class="group-row-label">Escala da fonte da casca</div></div>
            <select class="mac-select" data-cfg-num="escala_fonte_pct">
              ${[90, 100, 110, 120, 130].map((v) => `<option value="${v}" ${c.escala_fonte_pct === v ? "selected" : ""}>${v}%</option>`).join("")}
            </select>
          </div>
          ${sw("log_local_ativo", c.log_local_ativo, "Log local de diagnóstico", "Desligado por padrão. Zero telemetria externa.")}
        </div>
        <div class="group-card">
          <div class="group-row">
            <div><div class="group-row-label">Aero ${esc(state.versao || "")} · casca própria em Rust, motor WebView2 do sistema</div><div class="group-row-desc">Atualizar a partir de um aero.exe baixado por você. O arquivo .sha256 precisa estar ao lado; sem hash que confira, nada é instalado.${state.atualizacao_assinada ? " Assinatura Ed25519 também é exigida." : " Assinatura Ed25519 ainda sem chave publicada: só o SHA-256 é conferido."}</div></div>
            <button class="small-btn" id="cfg-update-file" style="white-space:nowrap;flex-shrink:0;">Atualizar de arquivo…</button>
          </div>
          <div class="group-row">
            <div><div class="group-row-label">Atualizações pelo GitHub</div><div class="group-row-desc">Consulta só a página pública de releases do repositório oficial (DizzySFz/Aero-Browser), sem conta e sem enviar histórico. Nada é baixado sem o seu clique; o instalador só roda se o SHA-256 conferir.</div></div>
            <button class="small-btn" id="cfg-check-updates" style="white-space:nowrap;flex-shrink:0;">Verificar atualizações</button>
          </div>
          ${sw("verificar_atualizacoes", c.verificar_atualizacoes, "Verificar ao abrir", "Uma consulta ao GitHub alguns segundos depois de abrir o Aero. Nada fica rodando com o Aero fechado.")}
        </div>
`;
    }

    box.querySelectorAll("[data-cfg-bool]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.cfgBool;
        send({ type: "update_config", patch: { [key]: !state.config[key] } });
      });
    });
    box.querySelectorAll("[data-cfg-seg]").forEach((btn) => {
      btn.addEventListener("click", () => {
        send({ type: "update_config", patch: { [btn.dataset.cfgSeg]: btn.dataset.val } });
      });
    });
    box.querySelectorAll("[data-cfg-str]").forEach((inp) => {
      inp.addEventListener("change", () => send({ type: "update_config", patch: { [inp.dataset.cfgStr]: inp.value } }));
    });
    box.querySelectorAll("[data-cfg-num]").forEach((sel) => {
      sel.addEventListener("change", () => send({ type: "update_config", patch: { [sel.dataset.cfgNum]: Number(sel.value) } }));
    });
    el("cfg-update-file")?.addEventListener("click", () => send({ type: "update_from_file" }));
    el("cfg-check-updates")?.addEventListener("click", () => send({ type: "check_updates" }));
  }

  // ==================== OVERLAYS & POPOVERS ====================
  function formatBytes(n) {
    const v = Number(n) || 0;
    if (v <= 0) return "";
    if (v < 1024) return `${v} B`;
    if (v < 1024 * 1024) return `${(v / 1024).toFixed(1)} KB`;
    if (v < 1024 * 1024 * 1024) return `${(v / (1024 * 1024)).toFixed(1)} MB`;
    return `${(v / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }
  function downloadStateLabel(d) {
    if (d.state === "concluido") {
      const size = formatBytes(d.received_bytes || d.total_bytes);
      return size ? `Concluído · ${size}` : "Concluído";
    }
    if (d.state === "erro") return "Falhou";
    if (d.state === "cancelado") return "Cancelado";
    if (d.state === "pausado") {
      const total = Number(d.total_bytes) || 0;
      const got = Number(d.received_bytes) || 0;
      if (total > 0) return `Pausado · ${Math.round((got / total) * 100)}% (${formatBytes(got)} de ${formatBytes(total)})`;
      return got > 0 ? `Pausado · ${formatBytes(got)}` : "Pausado";
    }
    if (d.state === "em-andamento") {
      const total = Number(d.total_bytes) || 0;
      const got = Number(d.received_bytes) || 0;
      if (total > 0) return `Baixando… ${Math.min(100, Math.round((got / total) * 100))}% (${formatBytes(got)} de ${formatBytes(total)})`;
      return got > 0 ? `Baixando… ${formatBytes(got)}` : "Baixando…";
    }
    return d.state || "Download";
  }
  function downloadPct(d) {
    const total = Number(d.total_bytes) || 0;
    const got = Number(d.received_bytes) || 0;
    if (total > 0) return Math.max(2, Math.min(100, Math.round((got / total) * 100)));
    return 30;
  }
  function renderDownloadsPop() {
    const dp = el("downloads-pop");
    dp.classList.toggle("show", state.overlay === "downloads");
    if (state.overlay !== "downloads") return;
    const items = state.store.downloads || [];
    dp.innerHTML = `
      <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;padding:2px 6px 8px;">
        <span style="font-size:13px;font-weight:650;">Downloads</span>
        <span style="font-size:11px;color:var(--text-3);">${items.length} ${items.length === 1 ? "arquivo" : "arquivos"}</span>
      </div>
      ${items.length ? `<div class="dl-pop-list">${items.slice(0, 8).map((d) => `
        <div class="dl-pop-row" style="flex-wrap:wrap;">
          <span class="tab-favicon internal" style="width:26px;height:26px;border-radius:8px;">${d.dangerous ? "!" : ICONS.download}</span>
          <div style="min-width:0;flex:1;">
            <div class="sb-row-title">${esc(d.filename)}</div>
            <div class="sb-row-sub ${d.dangerous ? "dl-danger" : ""}">${esc(d.dangerous ? "Atenção: executável · " + downloadStateLabel(d) : downloadStateLabel(d))}</div>
            ${(d.state === "em-andamento" || d.state === "pausado") ? `<div class="privacy-bar-track" style="margin-top:5px;"><div class="privacy-bar-fill" style="width:${downloadPct(d)}%"></div></div>` : ""}
          </div>
          ${(d.state === "em-andamento" || d.state === "pausado") ? `
            ${d.state === "em-andamento"
              ? `<button class="small-btn" data-dl-act="pausar" data-dl-id="${d.id}" title="Pausar download">Pausar</button>`
              : `<button class="small-btn" data-dl-act="retomar" data-dl-id="${d.id}" title="Retomar download">Retomar</button>`}
            <button class="small-btn" data-dl-act="cancelar" data-dl-id="${d.id}" title="Cancelar download">Cancelar</button>` : ""}
          ${d.state === "concluido" && d.path ? `
            <button class="small-btn" data-dl-open="${esc(d.path)}" title="Abrir arquivo">Abrir</button>
            <button class="small-btn" data-dl-reveal="${esc(d.path)}" title="Mostrar na pasta">Pasta</button>` : ""}
        </div>`).join("")}</div>` : `
        <div class="sb-empty" style="padding:14px 8px 10px;">${ICONS.download}<br>Nenhum download ainda.<br>Arquivos baixados pelo Aero aparecem aqui.</div>`}
      <div class="menu-sep"></div>
      <button class="small-btn" style="width:100%;" id="dl-pop-all">Abrir todos os downloads na barra lateral</button>`;
    dp.querySelectorAll("[data-dl-act]").forEach((b) => b.addEventListener("click", (e) => {
      e.stopPropagation();
      send({ type: "download_action", id: Number(b.dataset.dlId), action: b.dataset.dlAct });
    }));
    dp.querySelectorAll("[data-dl-open]").forEach((b) => b.addEventListener("click", (e) => {
      e.stopPropagation();
      send({ type: "open_download", path: b.dataset.dlOpen, reveal: false });
    }));
    dp.querySelectorAll("[data-dl-reveal]").forEach((b) => b.addEventListener("click", (e) => {
      e.stopPropagation();
      send({ type: "open_download", path: b.dataset.dlReveal, reveal: true });
    }));
    el("dl-pop-all")?.addEventListener("click", () => {
      state.overlay = "none";
      state.sidebar_open = true;
      state.sidebar_section = "downloads";
      render();
      notifyLayout();
    });
  }

  function showCtxMenu(x, y, items) {
    state.ctx_menu = { x: Number(x) || 0, y: Number(y) || 0, items: items || [] };
    renderOverlays();
  }
  function closeCtxMenu() {
    if (state.ctx_menu) {
      state.ctx_menu = null;
      renderOverlays();
    }
  }
  function renderCtxMenu() {
    const ctx = el("ctx-pop");
    if (!ctx) return;
    if (!state.ctx_menu || !state.ctx_menu.items || !state.ctx_menu.items.length) {
      ctx.classList.remove("show");
      ctx.innerHTML = "";
      return;
    }
    const items = state.ctx_menu.items;
    ctx.innerHTML = items.map((it, i) => it.sep
      ? `<div class="menu-sep"></div>`
      : `<button class="menu-item" role="menuitem" data-ctx-idx="${i}"><span>${esc(it.label)}</span>${it.shortcut ? `<span class="menu-shortcut">${esc(it.shortcut)}</span>` : ""}</button>`).join("");
    ctx.classList.add("show");
    const rect = ctx.getBoundingClientRect();
    const vw = window.innerWidth, vh = window.innerHeight;
    const left = Math.max(6, Math.min(state.ctx_menu.x, vw - rect.width - 6));
    const top = Math.max(6, Math.min(state.ctx_menu.y, vh - rect.height - 6));
    ctx.style.left = `${left}px`;
    ctx.style.top = `${top}px`;
    ctx.querySelectorAll("[data-ctx-idx]").forEach((b) => b.addEventListener("click", (e) => {
      e.stopPropagation();
      const it = items[Number(b.dataset.ctxIdx)];
      closeCtxMenu();
      if (it && typeof it.action === "function") it.action();
    }));
  }

  function renderOverview() {
    const ov = el("overview-overlay");
    ov.classList.toggle("show", state.overlay === "overview");
    if (state.overlay !== "overview") return;
    const q = state.overview_query.toLowerCase();
    const list = state.tabs.filter((t) => !q || (t.title || "").toLowerCase().includes(q) || (t.url || "").toLowerCase().includes(q));
    el("ov-grid").innerHTML = list.map((t) => `
      <div class="ov-card ${t.id === state.active_id ? "active" : ""}" data-ov-tab="${t.id}">
        <div class="ov-thumb">${esc(initialOf(t.title, t.url))}</div>
        <div class="ov-meta">
          <div class="sb-row-main"><div class="sb-row-title">${esc(t.title || "Nova aba")}</div><div class="sb-row-sub">${esc(domainOf(t.url) || "aero://nova-aba")}</div></div>
          <button class="pill-btn" data-ov-close="${t.id}" title="Fechar aba">${ICONS.close}</button>
        </div>
      </div>`).join("");
    el("ov-grid").querySelectorAll("[data-ov-tab]").forEach((c) => {
      c.addEventListener("click", (e) => {
        if (e.target.closest("[data-ov-close]")) return;
        send({ type: "activate_tab", id: Number(c.dataset.ovTab) });
        state.overlay = "none";
        render();
        notifyLayout();
      });
    });
    el("ov-grid").querySelectorAll("[data-ov-close]").forEach((b) => {
      b.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "close_tab", id: Number(b.dataset.ovClose) });
      });
    });
  }

  function renderOverlays() {
    const snap = el("snapshot-bg");
    const dim = el("stage-dim");
    const isPopover = ["menu", "privacy", "downloads", "customize", "suggestions"].includes(state.overlay);
    const hasSnap = isPopover && !!state.snapshot_url;
    snap.src = hasSnap ? state.snapshot_url : "";
    snap.classList.toggle("show", hasSnap);
    dim.classList.toggle("show", isPopover);

    el("menu-pop").classList.toggle("show", state.overlay === "menu");
    if (state.overlay === "menu") {
      el("menu-pop").innerHTML = `
        <button class="menu-item" data-act="new_tab"><span>Nova aba</span><span class="menu-shortcut">Ctrl+T</span></button>
        <button class="menu-item" data-act="new_window"><span>Nova janela</span><span class="menu-shortcut">Ctrl+N</span></button>
        <button class="menu-item" data-act="new_private"><span>Nova janela privada</span><span class="menu-shortcut">Ctrl+Shift+N</span></button>
        <button class="menu-item" data-act="reopen"><span>Reabrir aba fechada</span><span class="menu-shortcut">Ctrl+Shift+T</span></button>
        <div class="menu-sep"></div>
        <button class="menu-item" data-act="add_fav"><span>Adicionar aos favoritos</span><span class="menu-shortcut">Ctrl+D</span></button>
        <button class="menu-item" data-act="toggle_reading"><span>Salvar na Lista de Leitura</span></button>
        <button class="menu-item" data-act="find"><span>Buscar na página…</span><span class="menu-shortcut">Ctrl+F</span></button>
        <button class="menu-item" data-act="zoom_in"><span>Aumentar zoom</span><span class="menu-shortcut">Ctrl++</span></button>
        <button class="menu-item" data-act="zoom_out"><span>Diminuir zoom</span><span class="menu-shortcut">Ctrl+-</span></button>
        <div class="menu-sep"></div>
        <button class="menu-item" data-act="toggle_theme"><span>Alternar tema claro/escuro</span></button>
        <button class="menu-item" data-act="downloads"><span>Downloads</span><span class="menu-shortcut">Ctrl+J</span></button>
        <button class="menu-item" data-act="settings"><span>Configurações…</span><span class="menu-shortcut">Ctrl+,</span></button>`;
      el("menu-pop").querySelectorAll("[data-act]").forEach((b) => b.addEventListener("click", () => handleMenuAction(b.dataset.act)));
    }

    el("privacy-pop").classList.toggle("show", state.overlay === "privacy");
    if (state.overlay === "privacy") {
      const tab = activeTab();
      const url = tab ? tab.url || "" : "";
      const dom = domainOf(url) || (url ? "página local" : "aero://nova-aba");
      const isHttps = url.startsWith("https://");
      const isHttp = url.startsWith("http://");
      const isWeb = isHttps || isHttp;
      const blockerOn = state.config.bloqueio_ativo && !(state.config.excecoes_bloqueio || []).includes(dom.toLowerCase());
      const certBypass = (state.cert_inseguros || []).includes(dom.toLowerCase());
      const connText = certBypass
        ? "Certificado inválido — você escolheu continuar"
        : isHttps
        ? "Conexão criptografada (HTTPS válido)"
        : isHttp
          ? "Sem criptografia (HTTP) — evite dados sensíveis"
          : "Página local do Aero";
      const connColor = certBypass ? "var(--red, #FF453A)" : isHttps ? "var(--green)" : isHttp ? "var(--red, #FF453A)" : "var(--text-2)";
      const certText = certBypass
        ? "O certificado deste site não é confiável. O acesso foi liberado só até fechar o Aero e nenhuma senha será preenchida ou salva aqui."
        : isHttps
        ? "Certificado verificado pelo WebView2 do Windows. Certificados inválidos bloqueiam a página."
        : isHttp
          ? "Esta conexão não é criptografada e não exige certificado."
          : "Sem conexão externa nesta página.";
      const perm = (state.store.site_permissions || []).find((p) => p.domain === dom.toLowerCase());
      const permState = perm
        ? `câmera: ${perm.camera} · microfone: ${perm.microfone} · localização: ${perm.localizacao} · notificações: ${perm.notificacoes}`
        : "perguntar antes (padrão)";
      el("privacy-pop").innerHTML = `
        <div style="display:flex;align-items:center;gap:10px;margin-bottom:12px;">
          <span class="privacy-shield-circle" style="width:36px;height:36px;border-radius:10px;">${ICONS.shield}</span>
          <div style="min-width:0;">
            <div style="font-size:13.5px;font-weight:650;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${esc(dom)}</div>
            <div style="font-size:11.5px;color:${connColor};">${connText}</div>
          </div>
        </div>
        <div class="group-card" style="box-shadow:none;margin-bottom:10px;">
          <div class="group-row" style="padding:10px 12px;">
            <div><div class="group-row-label" style="font-size:12.4px;">Bloqueio neste site</div><div class="group-row-desc">Pausar só neste domínio</div></div>
            <button class="mac-switch" role="switch" aria-label="Bloqueio neste site" aria-checked="${blockerOn ? "true" : "false"}" id="priv-toggle-site"></button>
          </div>
          <div class="group-row" style="padding:10px 12px;">
            <span style="font-size:12.4px;">Rastreadores bloqueados</span>
            <strong>${tab ? tab.blocked_count || 0 : 0}</strong>
          </div>
          <div class="group-row" style="padding:10px 12px;">
            <div><div class="group-row-label" style="font-size:12.4px;">Permissões</div><div class="group-row-desc">câmera, microfone, localização</div></div>
            <span style="font-size:11.5px;color:var(--text-2);text-align:right;max-width:160px;">${esc(permState)}</span>
          </div>
        </div>
        <div style="display:flex;align-items:flex-start;gap:8px;padding:0 4px 10px;">
          <svg width="16" height="16" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" style="flex:none;margin-top:1px;color:var(--text-2);"><rect x="4.5" y="9" width="11" height="7.5" rx="2"/><path d="M7 9V6.8a3 3 0 016 0V9"/></svg>
          <div style="font-size:11.5px;line-height:1.45;color:var(--text-2);">${esc(certText)}</div>
        </div>
        <div style="display:flex;gap:8px;">
          <button class="small-btn" style="flex:1;" id="priv-clear-data" ${isWeb ? "" : "disabled"}>Apagar dados do site</button>
          <button class="small-btn primary" style="flex:1;" id="priv-open-report">Relatório</button>
        </div>`;
      el("priv-toggle-site")?.addEventListener("click", () => send({ type: "toggle_site_blocker", domain: dom }));
      el("priv-clear-data")?.addEventListener("click", () => {
        if (isWeb) {
          send({ type: "clear_site_data", domain: dom });
          state.overlay = "none";
          renderOverlays();
          notifyLayout();
        }
      });
      el("priv-open-report")?.addEventListener("click", () => {
        state.overlay = "none";
        state.sidebar_open = true;
        state.sidebar_section = "privacidade";
        render();
        notifyLayout();
      });
    }

    el("customize-pop").classList.toggle("show", state.overlay === "customize");
    if (state.overlay === "customize") {
      const sec = state.config.secoes_nova_aba || {};
      const wp = state.config.papel_parede_nova_aba || "aero-brisa";
      el("customize-pop").innerHTML = `
        <div style="font-weight:650;font-size:13px;padding:2px 6px 8px;">Personalizar página inicial</div>
        ${[
          ["favoritos", "Favoritos"],
          ["visitados_frequencia", "Visitados com frequência"],
          ["lista_leitura", "Lista de Leitura"],
          ["relatorio_privacidade", "Relatório de Privacidade"],
          ["abas_recentes", "Abas recentes"],
        ].map(([k, lbl]) => `
          <div style="display:flex;align-items:center;justify-content:space-between;padding:5px 6px;">
            <span style="font-size:12.4px;">${lbl}</span>
            <button class="mac-switch" style="transform:scale(0.84);" role="switch" aria-label="${lbl}" aria-checked="${sec[k] !== false ? "true" : "false"}" data-sp-sec="${k}"></button>
          </div>`).join("")}
        <div class="menu-sep"></div>
        <div style="padding:4px 6px;">
          <div style="font-size:11.5px;color:var(--text-2);margin-bottom:6px;">Papel de parede</div>
          <div style="display:flex;gap:6px;flex-wrap:wrap;">
            ${[["aero-brisa", "Brisa"], ["aero-noite", "Noite"], ["aero-neblina", "Neblina"], ["nenhum", "Limpo"]].map(([id, n]) => `
              <button class="small-btn ${wp === id ? "primary" : ""}" data-wp="${id}">${n}</button>`).join("")}
          </div>
          <button class="small-btn ${wp.startsWith("custom:") || wp.startsWith("data:") ? "primary" : ""}" style="width:100%;margin-top:8px;" id="cust-wp-custom">
            ${wp.startsWith("custom:") || wp.startsWith("data:") ? "Trocar imagem própria…" : "Escolher imagem própria…"}
          </button>
          ${state.private_mode ? `<div style="font-size:11px;color:var(--text-3);margin-top:6px;">Imagem própria não é salva em janela privada.</div>` : ""}
        </div>`;
      el("customize-pop").querySelectorAll("[data-sp-sec]").forEach((b) => b.addEventListener("click", () => {
        const k = b.dataset.spSec;
        const next = { ...(state.config.secoes_nova_aba || {}), [k]: !(state.config.secoes_nova_aba || {})[k] };
        send({ type: "update_config", patch: { secoes_nova_aba: next } });
      }));
      el("customize-pop").querySelectorAll("[data-wp]").forEach((b) => b.addEventListener("click", () => {
        send({ type: "update_config", patch: { papel_parede_nova_aba: b.dataset.wp } });
      }));
      el("cust-wp-custom")?.addEventListener("click", () => send({ type: "choose_wallpaper" }));
    }

    renderDownloadsPop();
    renderCtxMenu();

    el("suggestions-pop").classList.toggle("show", state.overlay === "suggestions" && state.suggestions.length > 0);
    if (state.overlay === "suggestions") {
      el("suggestions-pop").innerHTML = state.suggestions.map((sg) => `
        <button class="menu-item" data-sug-url="${esc(sg.url)}">
          <span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">${esc(sg.title)}</span>
          <span class="menu-shortcut">${esc(sg.kind === "favorito" ? "Favorito" : domainOf(sg.url))}</span>
        </button>`).join("");
      el("suggestions-pop").querySelectorAll("[data-sug-url]").forEach((b) => b.addEventListener("mousedown", (e) => {
        e.preventDefault();
        state.overlay = "none";
        state.address_focused = false;
        send({ type: "navigate", text: b.dataset.sugUrl });
        render();
        notifyLayout();
      }));
    }

    el("find-bar").classList.toggle("show", state.find_open);
    el("find-count").textContent = state.find_count;
  }

  function renderError() {
    const ep = el("error-panel");
    ep.classList.toggle("show", !!state.error_state);
    if (state.error_state) {
      const es = state.error_state;
      const isCert = es.kind === "certificado";
      el("err-title").textContent = es.title;
      el("err-desc").textContent = es.desc;
      el("error-panel").classList.toggle("cert", isCert);
      el("btn-err-retry").hidden = isCert;
      el("btn-err-back").hidden = !isCert;
      const adv = el("err-advanced");
      adv.hidden = !isCert;
      if (isCert) {
        adv.open = false;
        el("err-adv-text").textContent = es.can_proceed
          ? `Se você confia na rede e sabe o que está fazendo, pode continuar para ${es.host}. A exceção vale só até fechar o Aero, a barra mostrará “inseguro” e nenhuma senha será preenchida ou salva.`
          : `O certificado de ${es.host || "este site"} foi revogado. Por segurança, o Aero não permite continuar.`;
        el("btn-err-proceed").hidden = !es.can_proceed;
        el("btn-err-proceed").textContent = `Continuar para ${es.host} (inseguro)`;
      }
    }
  }

  function render() {
    applyThemeAndFlags();
    renderToolbar();
    renderSidebar();
    renderStartPage();
    renderSettings();
    renderOverview();
    renderOverlays();
    renderError();
  }

  function toggleOverlay(name) {
    if (state.overlay === name) {
      state.overlay = "none";
      render();
      notifyLayout();
      return;
    }
    const at = activeTab();
    const isWeb = at && at.url && !at.url.startsWith("aero://") && at.url !== "about:blank";
    if (isWeb && ["menu", "privacy", "downloads", "customize", "suggestions"].includes(name)) {
      send({ type: "request_snapshot", target_overlay: name });
    } else {
      state.overlay = name;
      render();
      notifyLayout();
    }
  }

  function handleMenuAction(act) {
    state.overlay = "none";
    if (act === "new_tab") send({ type: "new_tab" });
    else if (act === "new_window") send({ type: "new_window" });
    else if (act === "new_private") send({ type: "new_private_window" });
    else if (act === "reopen") send({ type: "reopen_closed" });
    else if (act === "add_fav") openAddFavoriteModal();
    else if (act === "toggle_reading") {
      const at = activeTab();
      if (at && at.url && !at.url.startsWith("aero://")) send({ type: "toggle_reading", title: at.title, url: at.url });
      else showToast("Abra uma página web primeiro.");
    } else if (act === "find") {
      state.find_open = true;
      renderOverlays();
      el("find-input").focus();
    } else if (act === "zoom_in") send({ type: "zoom", delta: 10 });
    else if (act === "zoom_out") send({ type: "zoom", delta: -10 });
    else if (act === "toggle_theme") {
      const next = state.effective_theme === "escuro" ? "claro" : "escuro";
      send({ type: "update_config", patch: { tema: next } });
    } else if (act === "downloads") {
      state.overlay = "none";
      toggleOverlay("downloads");
      return;
    } else if (act === "settings") {
      state.overlay = "settings";
    }
    render();
    notifyLayout();
  }

  function openEditFavoriteModal(b) {
    openModal({
      title: "Editar Favorito",
      desc: "Altere o nome exibido ou o endereço do atalho.",
      extraHtml: `
        <input id="m-fav-title" class="mac-input" style="width:100%;margin-bottom:8px;" placeholder="Nome" value="${esc(b.title)}">
        <input id="m-fav-url" class="mac-input" style="width:100%;" placeholder="https://..." value="${esc(b.url)}">`,
      okLabel: "Salvar",
      onOk: () => {
        const title = el("m-fav-title").value.trim();
        const url = el("m-fav-url").value.trim();
        if (url) send({ type: "update_bookmark", id: b.id, title, url });
      },
    });
  }

  function handleCommand(payload) {
    if (payload.command === "shortcut") {
      const a = payload.action;
      if (a === "new_tab") send({ type: "new_tab" });
      else if (a === "reopen_closed") send({ type: "reopen_closed" });
      else if (a === "close_tab") { if (state.active_id) send({ type: "close_tab", id: state.active_id }); }
      else if (a === "focus_address") focusAddress();
      else if (a === "find") { state.find_open = true; renderOverlays(); el("find-input").focus(); }
      else if (a === "reload") send({ type: "reload" });
      else if (a === "back") send({ type: "back" });
      else if (a === "forward") send({ type: "forward" });
      else if (a === "zoom_in") send({ type: "zoom", delta: 10 });
      else if (a === "zoom_out") send({ type: "zoom", delta: -10 });
      else if (a === "zoom_reset") send({ type: "zoom", delta: 0 });
      else if (a === "toggle_sidebar") { state.sidebar_open = !state.sidebar_open; render(); notifyLayout(); }
      else if (a === "overview") toggleOverlay("overview");
      else if (a === "new_private") send({ type: "new_private_window" });
      else if (a === "new_window") send({ type: "new_window" });
      else if (a === "downloads") { state.overlay = "none"; toggleOverlay("downloads"); }
      else if (a === "settings") { state.overlay = "settings"; render(); notifyLayout(); }
    } else if (payload.command === "open_overlay" && payload.overlay) {
      state.overlay = "none";
      toggleOverlay(payload.overlay);
    } else if (payload.command === "demo_confirm") {
      openModal({
        title: "Abrir aplicativo externo?",
        desc: "O site example.com quer abrir um protocolo externo (mailto:). Protocolos externos sempre pedem sua confirmação antes de abrir.",
        extraHtml: `<div style="font-size:12px;color:var(--text-2);padding:8px 10px;border-radius:8px;background:var(--bg-group);">mailto:contato@exemplo.com.br</div>`,
        okLabel: "Abrir",
        onOk: () => showToast("Abertura externa cancelada nesta demonstração"),
      });
    } else if (payload.command === "update_available") {
      const mb = ((payload.tamanho || 0) / (1024 * 1024)).toFixed(1).replace(".", ",");
      const portatil = !!payload.portatil;
      openModal({
        title: `Aero ${esc(payload.versao || "")} disponível`,
        desc: portatil
          ? `Você usa a versão ${esc(payload.atual || "")} portátil. Baixe o novo arquivo portátil na página oficial da versão.`
          : `Você usa a versão ${esc(payload.atual || "")}. Download de ${mb} MB do GitHub oficial; o SHA-256 é conferido antes de instalar. Favoritos, histórico, senhas e abas são mantidos.`,
        extraHtml: payload.notas ? `<div style="font-size:12px;color:var(--text-2);padding:8px 10px;border-radius:8px;background:var(--bg-group);white-space:pre-line;max-height:160px;overflow:auto;">${esc(payload.notas)}</div>` : "",
        okLabel: portatil ? "Abrir página da versão" : "Baixar e instalar",
        onOk: () => send({ type: portatil ? "open_release_page" : "download_update" }),
      });
    } else if (payload.command === "update_ready") {
      openModal({
        title: `Instalar o Aero ${esc(payload.versao || "")} agora?`,
        desc: "O SHA-256 do instalador confere com o publicado na release. O Aero vai fechar, instalar e abrir de novo. Seus dados ficam onde estão.",
        okLabel: "Instalar agora",
        onOk: () => send({ type: "install_update" }),
      });
    } else if (payload.command === "confirm_update") {
      const mb = ((payload.tamanho || 0) / (1024 * 1024)).toFixed(2).replace(".", ",");
      openModal({
        title: "Instalar esta versão do Aero?",
        desc: payload.assinado
          ? "O hash SHA-256 e a assinatura Ed25519 conferem."
          : "O hash SHA-256 confere com o arquivo .sha256. Este Aero ainda não tem chave de assinatura publicada: confira se você baixou o arquivo de uma fonte confiável.",
        extraHtml: `<div style="font-size:12px;color:var(--text-2);padding:8px 10px;border-radius:8px;background:var(--bg-group);word-break:break-all;"><strong>${esc(payload.arquivo || "")}</strong> · ${mb} MB<br>SHA-256 ${esc(payload.sha256 || "")}</div>`,
        okLabel: "Instalar",
        onOk: () => send({ type: "confirm_update", accept: true }),
        onCancel: () => send({ type: "confirm_update", accept: false }),
      });
    } else if (payload.command === "ask_permission") {
      const host = payload.host || "este site";
      const lembravel = !!payload.lembravel;
      openModal({
        title: `Permitir que ${host} possa ${payload.desc}?`,
        desc: "O Aero nunca libera recursos do computador sem você. Se não tiver certeza, bloqueie.",
        extraHtml: lembravel
          ? `<label style="display:flex;gap:8px;align-items:center;font-size:12.4px;"><input type="checkbox" id="m-perm-remember" checked> Lembrar para ${esc(host)}${payload.private ? " (só nesta janela privada)" : ""}</label>`
          : "",
        okLabel: "Permitir",
        cancelLabel: "Bloquear",
        onOk: () => send({ type: "permission_answer", id: payload.id, allow: true, remember: !!(el("m-perm-remember") && el("m-perm-remember").checked) }),
        onCancel: () => send({ type: "permission_answer", id: payload.id, allow: false, remember: !!(el("m-perm-remember") && el("m-perm-remember").checked) }),
      });
    } else if (payload.command === "ask_external") {
      const origem = payload.origem ? `O site ${payload.origem}` : "Este endereço";
      const uri = String(payload.uri || "");
      const shown = uri.length > 180 ? uri.slice(0, 180) + "…" : uri;
      openModal({
        title: "Abrir aplicativo externo?",
        desc: `${origem} quer abrir um aplicativo do Windows pelo protocolo ${payload.esquema}:. Só abra se você esperava por isso.`,
        extraHtml: `<div style="font-size:12px;color:var(--text-2);padding:8px 10px;border-radius:8px;background:var(--bg-group);word-break:break-all;">${esc(shown)}</div>`,
        okLabel: "Abrir",
        cancelLabel: "Não abrir",
        onOk: () => send({ type: "external_answer", id: payload.id, accept: true }),
        onCancel: () => send({ type: "external_answer", id: payload.id, accept: false }),
      });
    } else if (payload.command === "propose_save_password") {
      const dom = payload.domain || "";
      const usuario = payload.usuario || "";
      openModal({
        title: "Salvar senha no Aero?",
        desc: "A senha deste login será guardada no cofre local cifrado com Windows DPAPI. Mostrar ou copiar depois exigirá confirmação do Windows Hello (ou senha do Windows).",
        extraHtml: `<div style="font-size:12px;color:var(--text-2);padding:8px 10px;border-radius:8px;background:var(--bg-group);word-break:break-word;"><strong>${esc(dom)}</strong>${usuario ? `<br>Usuário: ${esc(usuario)}` : ""}</div>`,
        okLabel: "Salvar senha",
        cancelLabel: "Agora não",
        onOk: () => send({ type: "confirm_save_password", accept: true }),
        onCancel: () => send({ type: "confirm_save_password", accept: false }),
      });
    } else if (payload.command === "demo_tabmenu") {
      const t = state.tabs && state.tabs[0];
      showCtxMenu(240, 46, [
        { label: "Duplicar aba", action: () => t && send({ type: "duplicate_tab", id: t.id }) },
        { label: t && t.pinned ? "Desafixar aba" : "Fixar aba", action: () => t && send({ type: "toggle_pin", id: t.id }) },
        { sep: true },
        { label: "Fechar aba", shortcut: "Ctrl+W", action: () => t && send({ type: "close_tab", id: t.id }) },
        { label: "Reabrir aba fechada", shortcut: "Ctrl+Shift+T", action: () => send({ type: "reopen_closed" }) },
      ]);
    }
  }

  const modalQueue = [];
  function openModal(opts) {
    if (state.modal_open) { modalQueue.push(opts); return; }
    showModalNow(opts);
  }
  function showModalNow({ title, desc, extraHtml, okLabel, cancelLabel, onOk, onCancel }) {
    state.modal_open = true;
    notifyLayout();
    el("modal-title").textContent = title;
    el("modal-desc").textContent = desc;
    const ex = el("modal-extra");
    ex.innerHTML = extraHtml || "";
    ex.style.display = extraHtml ? "block" : "none";
    el("modal-ok").textContent = okLabel || "Confirmar";
    el("modal-cancel").textContent = cancelLabel || "Cancelar";
    el("modal-backdrop").classList.add("show");
    const close = () => {
      el("modal-backdrop").classList.remove("show");
      state.modal_open = false;
      const next = modalQueue.shift();
      if (next) showModalNow(next);
      else notifyLayout();
    };
    modalCancelHandler = () => {
      if (typeof onCancel === "function") onCancel();
      close();
    };
    el("modal-cancel").onclick = modalCancelHandler;
    el("modal-ok").onclick = () => { onOk(); close(); };
    setTimeout(() => el("modal-cancel").focus(), 0);
  }
  let modalCancelHandler = null;

  function openAddPasswordModal() {
    if (state.private_mode) {
      showToast("O cofre de senhas não é usado em janela privada");
      return;
    }
    openModal({
      title: "Adicionar senha ao cofre",
      desc: "A senha é cifrada com Windows DPAPI e só é preenchida em HTTPS no domínio exato. Nada é enviado para a nuvem.",
      extraHtml: `
        <input id="m-vault-domain" class="mac-input" style="width:100%;margin-bottom:8px;" placeholder="Domínio (ex.: github.com)" autocomplete="off" spellcheck="false">
        <input id="m-vault-user" class="mac-input" style="width:100%;margin-bottom:8px;" placeholder="Usuário ou e-mail" autocomplete="off" spellcheck="false">
        <input id="m-vault-pass" class="mac-input" type="password" style="width:100%;" placeholder="Senha" autocomplete="new-password">`,
      okLabel: "Salvar no cofre",
      onOk: () => {
        const domain = (el("m-vault-domain").value || "").trim();
        const usuario = (el("m-vault-user").value || "").trim();
        const senha = el("m-vault-pass").value || "";
        if (!domain || !usuario || !senha) {
          showToast("Informe domínio, usuário e senha para salvar");
          return;
        }
        send({ type: "vault_add", domain, usuario, senha });
      },
    });
  }

  function openAddFavoriteModal() {
    const at = activeTab();
    const defTitle = at && !at.url.startsWith("aero://") ? at.title : "GitHub";
    const defUrl = at && !at.url.startsWith("aero://") ? at.url : "https://github.com";
    openModal({
      title: "Adicionar aos Favoritos",
      desc: "O atalho aparece na sua Página Inicial e na barra lateral.",
      extraHtml: `
        <input id="m-fav-title" class="mac-input" style="width:100%;margin-bottom:8px;" placeholder="Nome" value="${esc(defTitle)}">
        <input id="m-fav-url" class="mac-input" style="width:100%;" placeholder="https://..." value="${esc(defUrl)}">`,
      okLabel: "Salvar",
      onOk: () => {
        const title = el("m-fav-title").value.trim() || "Favorito";
        const url = el("m-fav-url").value.trim();
        if (url) send({ type: "add_bookmark", title, url });
      },
    });
  }

  function openCreateGroupModal() {
    openModal({
      title: "Novo Grupo de Abas",
      desc: "Organize abas por projeto ou assunto localmente.",
      extraHtml: `<input id="m-grp-name" class="mac-input" style="width:100%;" placeholder="Ex.: Trabalho, Estudos">`,
      okLabel: "Criar",
      onOk: () => {
        const nome = el("m-grp-name").value.trim() || "Novo grupo";
        send({ type: "create_group", nome });
      },
    });
  }

  // ==================== EVENTOS ====================
  el("btn-win-close").addEventListener("click", () => send({ type: "win_close" }));
  el("btn-win-min").addEventListener("click", () => send({ type: "win_min" }));
  el("btn-win-max").addEventListener("click", () => send({ type: "win_max" }));

  // Arrastar janela pela barra superior vazia + duplo clique para maximizar
  el("toolbar").addEventListener("mousedown", (e) => {
    if (e.button !== 0) return;
    if (e.target.closest("button, input, .address-pill, .tab-chip")) return;
    send({ type: "win_drag" });
  });
  el("toolbar").addEventListener("dblclick", (e) => {
    if (e.target.closest("button, input, .address-pill, .tab-chip")) return;
    send({ type: "win_max" });
  });

  el("btn-sidebar").addEventListener("click", () => {
    state.sidebar_open = !state.sidebar_open;
    render();
    notifyLayout();
  });
  el("btn-back").addEventListener("click", () => send({ type: "back" }));
  el("btn-forward").addEventListener("click", () => send({ type: "forward" }));
  el("btn-share").addEventListener("click", () => {
    const at = activeTab();
    if (at && at.url) {
      navigator.clipboard?.writeText(at.url).catch(() => {});
      showToast("Endereço copiado!");
    }
  });
  el("btn-new-tab").addEventListener("click", () => {
    state.overlay = "none";
    send({ type: "new_tab" });
  });
  el("btn-overview").addEventListener("click", () => toggleOverlay("overview"));
  el("btn-menu").addEventListener("click", () => toggleOverlay("menu"));
  el("btn-sp-customize").addEventListener("click", () => toggleOverlay("customize"));
  el("btn-settings-close").addEventListener("click", () => { state.overlay = "none"; render(); notifyLayout(); });
  el("btn-ov-close").addEventListener("click", () => { state.overlay = "none"; render(); notifyLayout(); });
  el("btn-ov-new").addEventListener("click", () => { state.overlay = "none"; send({ type: "new_tab" }); });
  el("ov-search").addEventListener("input", (e) => { state.overview_query = e.target.value; renderOverview(); });
  el("btn-err-back").addEventListener("click", () => { state.error_state = null; send({ type: "cert_go_back" }); render(); notifyLayout(); });
  el("btn-err-proceed").addEventListener("click", () => { send({ type: "cert_proceed" }); });
  el("btn-err-retry").addEventListener("click", () => { state.error_state = null; send({ type: "reload" }); render(); notifyLayout(); });

  el("stage-dim").addEventListener("click", () => { closeCtxMenu(); closePopovers(); });
  document.addEventListener("mousedown", (e) => {
    if (state.ctx_menu && !e.target.closest("#ctx-pop")) closeCtxMenu();
  }, true);
  document.addEventListener("contextmenu", (e) => {
    if (!e.target.closest(".tab-chip, .sb-row, [data-fav-id]")) closeCtxMenu();
  });
  document.querySelectorAll(".sidebar-nav .nav-item[data-sb]").forEach((b) => {
    b.addEventListener("click", () => { state.sidebar_section = b.dataset.sb; renderSidebar(); });
  });
  el("sb-open-settings").addEventListener("click", () => { state.overlay = "settings"; render(); notifyLayout(); });

  // Find bar
  el("find-input").addEventListener("input", (e) => send({ type: "find", query: e.target.value, forward: true }));
  el("btn-find-prev").addEventListener("click", () => send({ type: "find", query: el("find-input").value, forward: false }));
  el("btn-find-next").addEventListener("click", () => send({ type: "find", query: el("find-input").value, forward: true }));
  el("btn-find-close").addEventListener("click", () => { state.find_open = false; send({ type: "find_clear" }); renderOverlays(); });

  // Atalhos globais quando foco está na casca
  window.addEventListener("keydown", (e) => {
    const ctrl = e.ctrlKey || e.metaKey;
    if (ctrl && e.key.toLowerCase() === "l") { e.preventDefault(); focusAddress(); }
    else if (ctrl && e.key.toLowerCase() === "t" && !e.shiftKey) { e.preventDefault(); send({ type: "new_tab" }); }
    else if (ctrl && e.shiftKey && e.key.toLowerCase() === "t") { e.preventDefault(); send({ type: "reopen_closed" }); }
    else if (ctrl && e.shiftKey && e.key.toLowerCase() === "l") { e.preventDefault(); state.sidebar_open = !state.sidebar_open; render(); notifyLayout(); }
    else if (ctrl && e.shiftKey && e.key.toLowerCase() === "o") { e.preventDefault(); toggleOverlay("overview"); }
    else if (ctrl && e.shiftKey && e.key.toLowerCase() === "n") { e.preventDefault(); send({ type: "new_private_window" }); }
    else if (ctrl && !e.shiftKey && e.key.toLowerCase() === "n") { e.preventDefault(); send({ type: "new_window" }); }
    else if (ctrl && e.key.toLowerCase() === "w") { e.preventDefault(); if (state.active_id) send({ type: "close_tab", id: state.active_id }); }
    else if (ctrl && e.key.toLowerCase() === "f") { e.preventDefault(); state.find_open = true; renderOverlays(); el("find-input").focus(); }
    else if (ctrl && e.key.toLowerCase() === "j") { e.preventDefault(); state.overlay = "none"; toggleOverlay("downloads"); }
    else if (ctrl && e.key === ",") { e.preventDefault(); state.overlay = "settings"; render(); notifyLayout(); }
    else if (ctrl && e.key === "0") { e.preventDefault(); send({ type: "zoom", delta: 0 }); }
    else if (ctrl && (e.key === "=" || e.key === "+")) { e.preventDefault(); send({ type: "zoom", delta: 10 }); }
    else if (ctrl && (e.key === "-" || e.key === "_")) { e.preventDefault(); send({ type: "zoom", delta: -10 }); }
    else if (!ctrl && e.altKey && e.key === "ArrowLeft") { e.preventDefault(); send({ type: "back" }); }
    else if (!ctrl && e.altKey && e.key === "ArrowRight") { e.preventDefault(); send({ type: "forward" }); }
    else if (ctrl && e.key.toLowerCase() === "d") { e.preventDefault(); openAddFavoriteModal(); }
    else if (ctrl && e.key.toLowerCase() === "r") { e.preventDefault(); send({ type: "reload" }); }
    else if (e.key === "F5") { e.preventDefault(); send({ type: "reload" }); }
    else if (e.key === "Escape") {
      if (state.modal_open && modalCancelHandler) { modalCancelHandler(); }
      else if (state.ctx_menu) { closeCtxMenu(); }
      else if (state.overlay !== "none") { state.overlay = "none"; render(); notifyLayout(); }
      else if (state.find_open) { state.find_open = false; renderOverlays(); }
    }
  });

  // Recebe estado completo vindo do Rust
  window.__AERO_RECEIVE = (payload) => {
    if (payload.type === "state") {
      const prevOverlay = state.overlay;
      state = { ...state, ...payload.state };
      const validIds = new Set((state.vault || []).map((v) => v.id));
      const cleaned = {};
      Object.keys(state.vault_revealed || {}).forEach((k) => {
        if (validIds.has(Number(k))) cleaned[k] = state.vault_revealed[k];
      });
      state.vault_revealed = cleaned;
      if (!isWebActive()) state.snapshot_url = "";
      if (payload.force_overlay) state.overlay = payload.force_overlay;
      else if (prevOverlay !== "none" && !payload.reset_overlay) state.overlay = prevOverlay;
      render();
      notifyLayout();
    } else if (payload.type === "snapshot") {
      state.snapshot_url = payload.data_url || "";
      if (payload.target_overlay === "address") {
        state.overlay = state.address_focused && state.suggestions.length > 0 ? "suggestions" : "none";
      } else {
        state.overlay = payload.target_overlay || "none";
      }
      render();
      notifyLayout();
    } else if (payload.type === "suggestions") {
      state.suggestions = payload.items || [];
      if (state.address_focused && state.suggestions.length > 0) {
        if (!isWebActive()) {
          state.snapshot_url = "";
          state.overlay = "suggestions";
        } else if (state.snapshot_url) {
          state.overlay = "suggestions";
        }
      } else if (state.overlay === "suggestions") {
        state.overlay = "none";
      }
      renderOverlays();
      notifyLayout();
    } else if (payload.type === "find_count") {
      state.find_count = payload.text || "0/0";
      el("find-count").textContent = state.find_count;
    } else if (payload.type === "toast") {
      showToast(payload.message);
    } else if (payload.type === "vault_reveal") {
      if (payload.id != null && typeof payload.senha === "string") {
        const id = Number(payload.id);
        state.vault_revealed = { ...(state.vault_revealed || {}), [id]: payload.senha };
        renderSidebar();
        setTimeout(() => {
          if (state.vault_revealed && state.vault_revealed[id] !== undefined) {
            const copy = { ...state.vault_revealed };
            delete copy[id];
            state.vault_revealed = copy;
            renderSidebar();
          }
        }, 20000);
        showToast("Senha visível por 20 segundos");
      }
    } else if (payload.type === "focus_address") {
      focusAddress();
    } else if (payload.type === "command") {
      handleCommand(payload);
    } else if (payload.type === "window_focus") {
      state.focused = !!payload.focused;
      el("app").classList.toggle("focused", state.focused);
    }
  };

  send({ type: "shell_ready" });
})();
