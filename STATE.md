# STATE.md — Projeto Aero

**Última atualização:** 2026-12-25 (distribuição pública v0.2.0)
**Marco atual:** M0 → D1 (redesenho visual) → M1 concluído → M2 concluído → M3 concluído → M4 concluído → M5 concluído → **Distribuição pública (código aberto + GitHub Releases)**
**Versão atual:** `0.2.1` · **Repositório:** https://github.com/DizzySFz/Aero-Browser (público) · **Última release:** https://github.com/DizzySFz/Aero-Browser/releases/tag/v0.2.1

## Ambiente verificado
- SO: Windows 11 (`10.0.26200.0`), 64 bits
- CPU: `Intel(R) Core(TM) i5-2400 CPU @ 3.10GHz` (4 núcleos / 4 threads)
- RAM: `15,89 GB`
- Tela: 1536×864, DPI 125% (janela Aero capturada em 1568×985 px físicos)
- WebView2 Runtime: `159.0.4402.78`
- Brave (baseline): `159.1.101.68`
- Inno Setup: `Inno Setup 7` (`%USERPROFILE%\AppData\Local\Programs\Inno Setup 7\ISCC.exe`)
- Toolchain instalada: `rustc 1.100.1`, `cargo 1.100.1`, VS Build Tools 2022 (`VC++ 14.44.35207`) + Windows 11 SDK (`10.0.26100.0`)
- Git: `2.56.1.windows.1`

## Skills registradas (15/15 — todas locais, do M0)
Consulta realizada em `search_marketplace` e repositórios públicos (`anthropics/skills` e GitHub). Não há skill oficial para navegador próprio em Rust + WebView2 (apenas skills comunitárias de Tauri, não adotadas). Todas as 15 skills foram criadas localmente em `.agents/skills/<nome>/SKILL.md` (versão `0.1.0`):
`arquitetura-rust-workspace`, `webview2-com-ciclo-vida`, `abas-janelas-suspensao`, `bloqueio-anuncios-rastreadores`, `privacidade-seguranca-navegador`, `senhas-cofre-dpapi`, `downloads-navegador`, `historico-favoritos-sqlite`, `acessibilidade-ui-windows`, `performance-memoria-processos`, `instalador-windows-webview2`, `atualizacao-segura-perfil`, `testes-benchmark-brave`, `design-ui-temas`, `empacotamento-identidade-exe`.

## Feito no M0
- [x] Instalação de Rust `1.100.1`, VS Build Tools 2022 e Windows 11 SDK `10.0.26100.0`.
- [x] Criação de `AGENTS.md`, `docs/dependencias.md`, 15 skills locais e repositório git local.
- [x] Workspace Cargo separado: `aero-core` (sem Win32/COM), `aero-platform` (WebView2 + placeholder Linux/Servo), `aero-win` (janela `tao` + barra Win32 + WebView2 `wry`/`webview2-com`/`windows 0.62`), `aero` (binário).
- [x] Ícone multi-tamanho próprio (`aero.ico`), manifesto Per-Monitor DPI V2 e `VERSIONINFO` em pt-BR.
- [x] `cargo test --workspace --offline`: **5 passaram, 0 falharam**.
- [x] Build release otimizado: `entregas/M0/aero-M0-v0.1.0.exe` (**`1,53 MB`**, SHA-256 `C0178392FF11BB72E22F36975F87C1BF0360559219B42C9A8661A5A497424F41`).
- [x] Teste de fumaça (`aero://nova-aba`): `ExitCode 0`, `0` processos órfãos.
- [x] Benchmark inicial Aero vs Brave (`docs/benchmark-m0-dados.json` e `docs/relatorio-M0.md`): `aero://nova-aba` mediana `600 ms`, `93,54 MB` PM, `310,89 MB` WS, CPU 60 s `0,1758%`; `example.com` quente Aero `101,79 MB` PM / `328,53 MB` WS vs Brave `173,55 MB` PM / `420,16 MB` WS.

## Entrega intermediária D1 — Redesenho visual Safari/Sequoia (2026-12-23)
Não é o M1 completo; é a conclusão/correção do redesenho visual que já estava sem commit no repositório, com a base funcional necessária para a casca não fingir recursos.

### Entregue e verificado
- [x] Janela frameless própria em Rust (DWM cantos/Mica/escuro, resize/snap Win32, semáforos próprios, tamanho inicial ajustado à área útil do monitor em DPI 125%).
- [x] Barra superior compacta (aba ativa integrada ao campo de endereço + chips de abas inativas), layout Separado opcional, abas com abrir/fechar/**duplicar**/**fixar**/**reordenar arrastando**/**reabrir fechada**, contador de suspensão, visão geral de abas e janela privada dedicada.
- [x] Barra lateral translúcida com Favoritos (filtrar/adicionar/editar/remover/contexto), Lista de Leitura, Histórico, Grupos de Abas (vazio honesto), Relatório de Privacidade, Downloads, Senhas (M3 honesto) e Configurações.
- [x] Página inicial com Favoritos, Visitados com frequência, Lista de Leitura, Relatório de Privacidade, Abas recentes, seções ligáveis/desligáveis, papéis de parede Brisa/Noite/Neblina/Limpo e **imagem própria** (seletor nativo `GetOpenFileNameW`, arquivo em `perfil/wallpaper/parede.<ext>`, rota local `http://aero-shell.localhost/wallpaper`, painel translúcido para contraste; recusada em privada).
- [x] Configurações com **10 seções** (Geral, Abas, Preenchimento, Senhas, Busca, Segurança, Privacidade, Sites, Extensões, Avançado), sem fingir recursos: senhas/DPAPI, adblock-rust, extensões, cartões/contatos e importação aparecem como pendentes/M3/M2.
- [x] Popovers/menus/diálogos: menu principal, downloads (progresso, executável perigoso, abrir/pasta), privacidade (conexão, certificado, permissões, apagar dados do site, relatório), personalizar página inicial, buscar na página (`window.find` + contador), menu de contexto de aba/favorito, modal de confirmação de protocolo externo (demonstração visual) e toasts.
- [x] Tema Sistema/Claro/Escuro aplicado na hora; `role="switch"`/`aria-checked`/`aria-label`; `prefers-reduced-motion` + opção Reduzir movimento; opção de desligar superfícies translúcidas; permissões de página negadas por padrão; links `window.open`/`target=_blank` abertos em nova aba do Aero.
- [x] Base funcional Rust: captura de downloads WebView2 (`DownloadStarting`/`DownloadCompleted`) persistida em `dados.json` (exceto privada), atalhos de páginas de conteúdo via script de inicialização, zoom, `ClearSiteData` (localStorage/sessionStorage/IndexedDB/caches + cookies), suspensão básica `ICoreWebView2_3::TrySuspend`/`Resume` respeitando tempo fixadas/exceções, leitura de JSON tolerante a BOM UTF-8.
- [x] `cargo test --workspace --offline`: **10 passaram, 0 falharam**; `node --check crates/aero/assets/shell.js`: OK; build release offline: OK.
- [x] **Referências pesquisadas e registradas** em `docs/relatorio-design.md`: Apple Newsroom macOS Sequoia; Apple HIG Toolbars, Materials, Dark Mode; Apple Support (página inicial, personalizar janela/abas, grupos/visão geral de abas, atalhos). Nenhum ícone/fonte/arte/marca da Apple foi usado; ícones são SVG próprios e a fonte é Segoe UI Variable do Windows.
- [x] **44 capturas** em `docs/prints/` (pares claro/escuro lado a lado, privada, papel de parede próprio, menus, popovers, confirmação, busca, configurações). Script `scripts/capture-shots.ps1` corrigido (topmost + DWM + JSON sem BOM) e regenerado; as capturas antigas corrompidas foram substituídas.
- [x] Executável entregue: `entregas/M1-design/aero-M1-design-v0.1.0.exe` (**`2.397.696 bytes` / `2,29 MB`**, SHA-256 `21BF6CA33993C40C803805E5EA00A7FA6E2546B59F781BC18404940B811C88ED`).
- [x] Relatório completo em `docs/relatorio-design.md`.
- [x] `docs/dependencias.md` atualizado: **nenhuma crate nova**; `windows 0.62` ganhou features `Win32_UI_Controls_Dialogs` (seletor de imagem) e `Win32_UI_Shell` (abrir download no Explorer).

### Benchmark D1 vs Brave (`docs/benchmark-design-dados.json`, 3 repetições, mesma máquina/rede, perfis limpos)
- **`aero://nova-aba` quente:** mediana `674 ms` (< 1 s), `113,74 MB` PM, `343,59 MB` WS, 7 processos; CPU 60 s parado **`0,169%`**.
- **`example.com` quente:** Aero `1023 ms`, `136,29 MB` PM, `422,04 MB` WS vs Brave `565 ms`, `188,97 MB` PM, `423,88 MB` WS → Aero **ganha `-52,68 MB` PM (`-27,9%`)**, **empata em WS (`-0,4%`)** e **perde `+458 ms` na abertura**.
- **`example.com` frio:** Aero `1170 ms` / `134,07 MB` PM / `408,54 MB` WS vs Brave `715 ms` / `171,27 MB` PM / `403,43 MB` WS → Aero ganha PM (`-21,7%`), empata/perde WS (`+1,3%`) e perde abertura (`+455 ms`). Critério de abertura do Brave (janela/título) é mais otimista que o do Aero (`PageLoadEvent::Finished` + `ReadyPing`).
- **Regressão real do redesenho vs M0:** `aero://nova-aba` subiu `+20,2 MB` PM / `+32,7 MB` WS; `example.com` quente subiu `+34,5 MB` PM / `+93,5 MB` WS. O binário subiu de `1,53 MB` para `2,29 MB`. A meta `< 150 MB` parado continua cumprida em **Private Bytes** (`113,74 MB`) e **não cumprida em Working Set** (`343,59 MB`, piso de 6 processos WebView2; `aero.exe` sozinho = `21,79 MB` WS / `3,64 MB` PM).
- **10 abas (referência NÃO equivalente):** Aero `424,05 MB` WS / `138,82 MB` PM / 8 processos vs Brave `896,86 MB` WS / `369,29 MB` PM / 12–16 processos. O Aero usa **carregamento preguiçoso** (só a aba ativa carrega; as outras 9 ficam leves até clicar), então isso não é comparação de 10 abas carregadas. Benchmark justo de 10 abas carregadas + suspensão fica para M2/M5.
- **Fechamento limpo comprovado em teste separado no executável entregue:** `WM_CLOSE` na janela real fechou `aero.exe` em `95/66 ms`; toda a árvore de 7 processos sumiu em `376/316 ms`, **`0` órfãos**; `--auto-close-ms 2500` → `ExitCode 0`, `0` processos restantes.
- **Correções nos scripts:** `benchmark-m1.ps1` passou a enviar `WM_CLOSE` à janela `Window Class` real (o `CloseMainWindow()` do PowerShell às vezes escolhia a janela auxiliar `Tao Thread Event Target`) e a esperar os filhos do WebView2 encerrarem antes de contar órfãos. O campo `orphan_count` do JSON gerado antes dessa correção está inflado (contava filhos antes do teardown) e **não deve ser usado**; o teste separado acima é a evidência válida.

### Falhou / limitações reais registradas na D1
- **Working Set `< 150 MB` continua não atingido** (`343,59 MB` WS em `aero://nova-aba`), agravado pelo redesenho (`+32,7 MB` WS vs M0). Private Bytes (`113,74 MB`) cumpre o orçamento.
- **Abertura mais lenta que o Brave** em `example.com` (`1023 ms` vs `565 ms` quente; `1170 ms` vs `715 ms` frio), mesmo com a ressalva de critério de medição.
- **Abertura de `example.com` ficou mais lenta que no M0** (`1023 ms` vs `791 ms` quente), possivelmente pela casca HTML mais pesada e mais um processo renderer.
- **Visão geral de abas:** cartões usam monogramas/letras em gradiente, **não miniaturas reais** das páginas.
- **Transparência:** `backdrop-filter` CSS + Mica DWM apenas onde suportado; **não há blur/vibrancy nativo** atrás da janela inteira como no macOS.
- **Sem validação interativa automática:** seletor nativo de imagem não foi clicado (rota `/wallpaper` validada por captura com arquivo de demonstração); atalhos originados de dentro de página web, download real ponta a ponta e `TrySuspend`/`Resume` em execução longa não foram exercitados manualmente (código compilado e estados visuais renderizados por `--view`). Busca usa `window.find` (sem destaque próprio nem contagem em iframes).
- **Tema “Sistema” não muda ao vivo** quando o Windows troca claro/escuro com o Aero aberto; a troca manual em Configurações › Avançado é imediata.
- **M1 ainda incompleto:** múltiplas janelas independentes, páginas de erro em pt-BR e zoom persistido por site não foram implementados nesta entrega.
- **Fora de escopo (permanece M2–M5):** bloqueio real `adblock-rust` + listas offline (contagem de rastreadores na página inicial é ilustrativa/armazenada no perfil de demonstração da captura; UI avisa M2), suspensão agressiva `MemoryUsageTargetLevel=Low` e benchmark de 10 abas carregadas, cofre DPAPI/senhas, importação de favoritos/histórico, SQLite, pausa/retomada de downloads, certificados/permissões granulares por site, confirmação real de protocolos externos, instalador Inno Setup 7, atualização verificada e hospedagem online.
- **Capturas usam dados de demonstração** gerados por script em perfil temporário; downloads mostrados nas capturas são simulados no `dados.json` de demonstração (o código real de captura existe, sem download grande real testado).

## Marco M1 — Navegador utilizável (2026-12-23)
### Entregue e verificado
- [x] Múltiplas janelas independentes: `ShellCmd::NewWindow` (`Ctrl+N` casca + páginas, menu “Nova janela”), opção `--new-window` sem restaurar sessão; janela normal usa o mesmo perfil, privada usa perfil temporário. Cada janela é um processo `aero.exe` próprio.
- [x] Páginas de erro em pt-BR: `NavigationCompleted` direto no WebView2 de conteúdo; tabela em `aero-core/src/error_page.rs` (DNS, conexão, timeout, reset, redirecionamento, certificado) com painel próprio + “Tentar novamente”; falha também emite `ReadyPing`.
- [x] Zoom persistido por site: `site_host` + `site_zoom`/`set_site_zoom` em `SitePermission.zoom_pct` (`dados.json`, exceto privada), reaplicado em `TabLoaded`; permissões por site padrão “bloquear” com helpers em `aero-core`.
- [x] `cargo test --workspace --offline`: **12 passaram, 0 falharam**; `node --check shell.js` OK; build release offline OK.
- [x] Fumaça: erro DNS `https://site-inexistente-aero.invalid/` pronto em `1008 ms`, `ExitCode 0`, screenshot `docs/prints/m1-erro-pt-br.png`; duas janelas (`--new-window`) vivas simultaneamente, fechar uma mantém a outra, fechar a segunda deixa `0` processos `aero`.
- [x] Entrega: `entregas/M1/aero-M1-v0.1.0.exe` (`2.789.888 bytes`, SHA-256 `9181912D7933CB40A8BD9884F9EB5BAFB487DB2152C063F7D6EF7482ACFB526B`); relatório `docs/relatorio-M1.md`.
- [x] `docs/dependencias.md`: registradas `adblock 0.14.0` (MPL-2.0), `rusqlite 0.44.0` (MIT, bundled), `sha2 0.11.3`, `ed25519-dalek 3.0.0` (baixadas do crates.io, ainda não usadas pelo binário M1).

### Limitações M1
- Janelas em processos separados; sem sincronização instantânea entre janelas e gravações em `dados.json` ainda são “última vence” (SQLite resolve no M3).
- Zoom por site só para `http`/`https` não privado; erro por aba ativa fica em memória; HTTP 4xx/5xx não é página de erro própria.
- Sem benchmark M1 novo (referência segue a D1); validação manual humana completa de atalhos não foi feita nesta sessão.
- **Nota posterior (M2):** este executável M1 tem o defeito de visibilidade do conteúdo web (HWND contêiner do `wry` oculto por `.with_visible(false)` + `SetIsVisible(true)` apenas); corrigido no M2 (`wv.set_visible`), cujo executável substitui o M1 para uso real.

## Marco M2 — Bloqueio real e suspensão agressiva (2026-12-23)
### Entregue e verificado
- [x] Motor `adblock 0.14.0` real em `crates/aero-core/src/blocker.rs` com **lista offline embutida** (`adblock-offline.txt`, 106 regras: 76 de rede + 30 cosméticas); nenhuma lista baixada/atualizada em segundo plano.
- [x] Bloqueio de rede via `WebResourceRequested` + `AddWebResourceRequestedFilter("*", ALL)` em cada aba de conteúdo; mapeia contexto do WebView2 para tipo do adblock, respeita `bloqueio_ativo` e `excecoes_bloqueio` por domínio, responde `403` vazio e emite `AppEvent::Blocked`.
- [x] Contagem real: `TabSummary.blocked_count` (selo de escudo) e `privacy_stats` por domínio em `dados.json` (fora de janela privada), com `AeroStore::record_blocked` + teste unitário; IPC limitado a cada 350 ms.
- [x] Filtragem cosmética real: `url_cosmetic_resources` + `hidden_class_id_selectors` injetados em `TabLoaded` como `<style id="aero-cosmetic">` (JSON escapado); teste garante que não esconde `body`/`.card`.
- [x] Suspensão agressiva: `TrySuspend`/`Resume` + `ICoreWebView2_19::SetMemoryUsageTargetLevel(LOW/NORMAL)` para abas de fundo elegíveis, com fallback `LOW` se `TrySuspend` falhar; exceções reais para áudio (`ICoreWebView2_8::IsDocumentPlayingAudio`), download em andamento, abas fixadas e `excecoes_suspensao`.
- [x] **Correção crítica de visibilidade:** WebViews de conteúdo com `.with_visible(false)` tinham o HWND contêiner do `wry` oculto; `controller.SetIsVisible(true)` não o mostrava. Trocado por `wv.set_visible(true/false)` em `apply_layout`/`hide_all_content`. O defeito existia desde a D1 e afetava o executável M1 (conteúdo web invisível); **o M2 corrige e substitui o M1**.
- [x] Scripts: `scripts/benchmark-m2.ps1` (página local com 3 rastreadores + 2 blocos cosméticos, 3 cenários × 3 repetições), flags só de benchmark `--eager-tabs`, `--bench-suspend-sec`, `--bench-no-suspend`.
- [x] `cargo test --workspace --offline`: **16 passaram, 0 falharam**; `node --check shell.js` OK; build release offline OK.
- [x] Fumaça visual real: `docs/prints/m2-bloqueio.png` (janela inteira `1568x985` capturada com `SetProcessDPIAware`) mostra página local em pt-BR sem os dois blocos coloridos, selo de escudo `3` e `dados.json` com `127.0.0.1 = 3` bloqueios.
- [x] Benchmark (`docs/benchmark-m2-dados.json`, medianas de 3): 1 aba ativa `1052 ms` / WS `402,48 MB` / PM `130,97 MB` / 8 proc / 3 bloqueados / 0 órfãos; 10 abas **sem** suspensão `2149 ms` / WS `882,04 MB` / PM `312,59 MB` / 17 proc / 30 bloqueados / 0 órfãos; 10 abas **com** suspensão `2162 ms` / WS `633,99 MB` / PM `313,46 MB` / 17 proc / 30 bloqueados / 0 órfãos.
- [x] Entrega: `entregas/M2/aero-M2-v0.1.0.exe` (`4.433.408 bytes` / `4,23 MB`, SHA-256 `0E0AF4C3D9F5FD46EE5E5DAF1B6A879D4D9350280D34B86E9353804D774800BB`); relatório `docs/relatorio-M2.md`.

### Limitações M2
- Lista offline compacta (106 regras), não é EasyList completa; sites complexos ainda exibem anúncios não cobertos e bloqueios podem quebrar scripts de terceiros; exceções por domínio só via configuração (`excecoes_bloqueio`), sem UI dedicada para editá-las.
- Cosmético genérico consulta apenas a lista fixa de 35 classes/ids comuns (`GENERICOS_CLASSES`/`GENERICOS_IDS`), não todas as classes do DOM; sem filtros procedurais/scriptlets na lista atual.
- Suspensão reduz Working Set (−28,1% nas 10 abas: `882,04 → 633,99 MB`), mas **não** Private Bytes (`312,59 → 313,46 MB`) e os processos `msedgewebview2` continuam existindo; orçamento `< 150 MB` não é cumprido (1 aba WS `402,48 MB`/PM `130,97 MB`; 10 abas WS `633,99 MB`/PM `313,46 MB`).
- Abertura: 1 aba local `1052 ms` (levemente acima de 1 s); 10 abas carregadas `2162 ms` (acima da meta `< 1 s`). Sem comparação com Brave neste marco (fica para o benchmark final M5).
- WebSockets/recursos internos podem não passar por `WebResourceRequested`; janela privada bloqueia mas não persiste estatísticas.

## Marco M3 — Dados locais (SQLite), downloads próprios e cofre de senhas (2026-12-24)
### Entregue e verificado
- [x] **SQLite versionado (`aero.db`):** `crates/aero-core/src/storage.rs` com `rusqlite 0.44.0` (`bundled`), WAL, `PRAGMA user_version = 1` e tabelas `meta`, `bookmarks`, `reading_list`, `history`, `downloads`, `privacy_stats`, `site_permissions`, `vault_entries`. `load_store`/`save_store` transacionais; migração única de `dados.json` legado para `aero.db` com backup `dados.json.migrado` (`load_store_migrating_legacy`). `persist_store`/`persist_all` usam o banco; janela privada continua sem banco.
- [x] **Importação de favoritos:** `crates/aero-core/src/import.rs` lê HTML Netscape e JSON Chromium, valida apenas `http`/`https`, deduplica URLs no destino; UI em Favoritos › **Importar** (oculto em privada) com seletor nativo (`GetOpenFileNameW`) e toast de resultado.
- [x] **Downloads próprios:** `DownloadStarting` via `ICoreWebView2_4` (substitui manipuladores do `wry`) com pasta configurável (`IFileOpenDialog` + fallback `FOLDERID_Downloads`), opção de perguntar onde salvar, nome único (`arquivo (1).ext`), sanitização de nome, marcação de extensões perigosas (`.exe`, `.msi`, `.bat`, `.cmd`, `.scr`, `.ps1`, `.vbs`, `.js`) e controles reais **Pausar/Retomar/Cancelar** (`ICoreWebView2DownloadOperation`) + **Abrir/Pasta**; estado/progresso persistidos no SQLite. Pausa (`INTERRUPTED` + `USER_PAUSED`) é mantida retomável; `limpar_downloads_ao_fechar` limpa só a lista, preservando arquivos.
- [x] **Cofre de senhas DPAPI:** `crates/aero-win/src/vault.rs` (`CryptProtectData`/`CryptUnprotectData` + entropia `AeroCofreDPAPI-v1`); texto puro nunca gravado em JSON/SQLite/log; `vault_entries.blob` opaco. Revelar/copiar exige confirmação `UserConsentVerifier` (Windows Hello/PIN) ou, sem Hello, `CredUIPromptForWindowsCredentialsW` + `LogonUserW` (conta sem senha utilizável é negada). UI na barra lateral **Senhas** (some em privada): lista, "+ Adicionar", Mostrar (20 s), Copiar, Excluir com modal.
- [x] **Salvar/preencher senhas (opt-in, padrão desligado):** `CONTENT_LOGIN_HOOK_JS` observa envio de formulário com senha em HTTPS no domínio exato e emite `login_submit` → modal "Salvar senha no Aero?"; `preencher_senhas_auto` injeta `build_autofill_script` só em HTTPS, domínio exato, fora de privada e após carregamento bem-sucedido. Normalização consistente (`normalize_host`: minúsculas, sem `www.`/ponto final/espaços).
- [x] **Correção de limpeza privada:** `tao::EventLoop::run` encerra o processo via `std::process::exit` (código pós-`run` nunca executava). Ao fechar janela privada, `shutdown_all` dispara auxiliar `aero.exe --cleanup-dir <pasta>` (sem janela, encerra em seguida) que apaga `%TEMP%/aero-privado-*` após os filhos do WebView2 soltarem os arquivos; smoke confirma **0 pastas novas**.
- [x] `cargo test --workspace --offline`: **29 passaram, 0 falharam** (`aero-core` 27, `aero-win` 2); `node --check crates/aero/assets/shell.js` OK; build release offline OK.
- [x] Fumaça automatizada (`scripts/smoke-m3.ps1` → `docs/smoke-m3-dados.json`): migração OK (schema 1, 2 favoritos/1 leitura/2 histórico/1 download/1 privacidade, `dados.json.migrado`); download real de 1.048.576 bytes com SHA-256 igual ao servido e registro `concluido` 1048576/1048576; `limpar_downloads_ao_fechar` zera lista e preserva arquivo; privada sem sobra temporária; **0 órfãos** em todos.
- [x] Capturas reais em `docs/prints/`: 6 pares claro/escuro `par-m3-senhas.png`, `par-m3-downloads.png`, `par-m3-salvar-senha.png`, `par-m3-config-geral.png`, `par-m3-config-senhas.png`, `par-m3-favoritos-importar.png` (+12 imagens individuais), geradas por `scripts/capture-m3.ps1` com perfil de demonstração migrado e blobs DPAPI reais de senhas de demonstração (`scripts/seed-m3-vault.py`).
- [x] Entrega: `entregas/M3/aero-M3-v0.1.0.exe` (`5.824.512 bytes` / `5,55 MB`, SHA-256 `712591A3B120C4650480A1755EF2210A4B35F43F3558FE49041188F84238E49B`); relatório `docs/relatorio-M3.md`.

### Limitações M3
- Diálogos interativos de identidade (Windows Hello/PIN e CredUI/LogonUserW) não foram acionados por automação; revelar/copiar uma senha real precisa ser experimentado manualmente por João.
- Cliques de UI em Pausar/Retomar/Cancelar, Abrir/Pasta, escolher pasta, importar favoritos e confirmar "Salvar senha" não foram clicados por automação nesta sessão; o download real foi validado ponta a ponta e os estados visuais foram renderizados a partir de dados de demonstração.
- Gancho de login baseado em evento `submit` + `input[type=password]`: logins por etapas, passkeys/WebAuthn, iframes e SPAs que não emitem `submit` podem não ser detectados; só HTTPS é considerado.
- Importação cobre HTML Netscape e JSON Chromium (não CSV nem SQLite do Firefox).
- Sem benchmark M3 novo; comparação justa com Brave segue para o M5.

## Marco M4 — Segurança e privacidade (2026-12-24)
Continuação do OpenCode (que só deixou `scripts/_inspect.py` com a inspeção das APIs). Detalhes em `docs/relatorio-M4.md`.
### Entregue e verificado
- [x] **Certificado inválido:** `ICoreWebView2_14::add_ServerCertificateErrorDetected` com `CANCEL` padrão; aviso próprio em pt-BR por causa (`aero-core/src/security.rs`); "Continuar (inseguro)" só em "Avançado", vale até fechar o Aero, nunca para revogado; hosts liberados nunca recebem nem salvam senha.
- [x] **Permissões por site:** `add_PermissionRequested` próprio + `SetSavesInProfile(false)`; padrão novo perguntar (câmera/microfone/localização/notificações) e bloquear (reprodução automática); modal com "Lembrar"; Configurações › Sites edita/redefine por site.
- [x] **Protocolos externos:** confirmação obrigatória (navegação, `LaunchingExternalUriScheme`, barra, `window.open`); esquemas de ataque proibidos; abre por `ShellExecuteW` só após "Abrir".
- [x] **Tema do Windows ao vivo:** `WindowEvent::ThemeChanged` + reconferência ao ganhar foco.
- [x] Preenchimento e salvamento de senhas do próprio WebView2 desligados.
- [x] Modais não ficam mais escondidos atrás da página (inclui "Salvar senha" do M3); fila de modais; Esc cancela.
- [x] `cargo test --workspace --offline`: **32 passaram, 0 falharam**; `node --check` OK; build release OK.
- [x] Fumaça release (`scripts/smoke-m4.ps1` → `docs/smoke-m4-dados.json`, 7 casos, 0 órfãos): vencido → aviso específico; válido carrega; modal de localização; modal `mailto:`; `ms-msdt:` bloqueado. Capturas `docs/prints/m4-*.png`.
- [x] Auditoria (`scripts/auditoria-m4.py` → `docs/auditoria-m4-dados.json`): 0 crates de rede, 0 chamadas de rede na casca, 1 botão sem nome corrigido → 0.
- [x] Entrega: `entregas/M4/aero-M4-v0.1.0.exe` (`5.930.496 bytes`, SHA-256 `B3887B2F207AC6F2813AD64C991A406BFB9E2B4D652305C4A5C1E33D8AC495BE`).
### Limitações M4
- Não clicados por automação: "Continuar (inseguro)", "Lembrar" + gravação, "Abrir" externo, Configurações › Sites. Tema ao vivo não exercitado (exigiria mudar o tema do Windows do João).
- badssl.com resetou a conexão em várias rodadas (`self-signed`/`wrong.host` na rodada release): sem evento de certificado o Aero mostra "Conexão interrompida" (página continua bloqueada).
- Erro de certificado em sub-recurso: cancelado e só registrado no log local.
- Sites com zoom salvo antes do M4 mantêm permissões "bloquear" do padrão antigo.
- Sem benchmark novo (CPU em 100% por outros programas durante a sessão); `wry` desliga SmartScreen; acessibilidade só por análise estática.

## Marco M5 — Instalador, atualização verificada e benchmark final (2026-12-24)
Detalhes em `docs/relatorio-M5.md`.
### Entregue e verificado
- [x] **Instalador por usuário** (`installer/aero.iss`, Inno Setup 7): `%LOCALAPPDATA%\Programs\Aero`, sem administrador, pt-BR, detecção do WebView2 (HKLM/HKCU `EdgeUpdate\Clients\{F3017226-…}`), atalhos, desinstalador que pergunta antes de apagar dados (padrão Não; silencioso só com `/APAGARDADOS`). Nenhum serviço/tarefa.
- [x] **Atualização local verificada:** Configurações › Avançado › "Atualizar de arquivo…" (e `--aplicar-atualizacao`); exige `.sha256` ao lado; Ed25519 (`.sig`) obrigatória quando houver chave embutida; troca segura com `aero.old.exe` e desfazer; URL online vazia e chave `None`.
- [x] Versão `0.2.0`. `cargo test --workspace --offline`: **36 passaram, 0 falharam**.
- [x] Teste do instalador final (`docs/teste-instalador-m5-dados.json`): instala/abre/fecha/atualiza (recusa sem hash e com hash errado; aceita hash certo)/desinstala sem sobras, 0 processos.
- [x] Benchmark final (`docs/benchmark-m5-dados.json`, medianas de 3, perfis limpos): 1 aba Aero `1431 ms` / PM `137,37` / WS `437,29` / CPU `0,10%` vs Brave `1250 ms` / `169,94` / `404,07` / `1,62%`; 10 abas Aero `2685 ms` / PM `326,54` / WS `950,36` vs Brave `1276 ms` / `342,22` / `858,30`; 10 abas + 40 s Aero WS `589,72` (suspensão) vs Brave `873,19`. **Aero perde em abertura (todos os casos) e em WS com tudo carregado**; ganha em memória privada, CPU parado e com suspensão.
- [x] Fechamento limpo com 10 abas (`docs/fechamento-m5-dados.json`): 17 processos encerrados em 616–3339 ms, 0 restantes.
- [x] Entrega: `entregas/M5/aero-M5-v0.2.0-instalador.exe` (`3.931.630 bytes`, SHA-256 `4FF01DA121D9D2A9FD1DD0FFB1C5C16C8E79FB87087A45FF8641230BFF5BE07E`) e `aero-M5-v0.2.0.exe` (`6.046.720 bytes`, SHA-256 `2AF317D6305C09A1E7DD5383CDB837ADAFCF8917B6C1EDCEC9D87DF481470C1D`) + `.sha256`.
### Limitações M5
- Benchmark com a máquina carregada (VirtualBox + automação de outra sessão; carga de 12% a 100%); ponto fora da curva de `25.126 ms` na abertura (Aero, 10 abas + suspensão, rodada 3).
- 3 tentativas refeitas porque a janela foi fechada por fora (origem não identificada; o Aero salvou a sessão, então não travou).
- Fechamento no benchmark não comparável: o Brave pede "Fechar todas as guias?" (captura `docs/prints/m5-brave-fechar-0.png`); no Aero o `CloseMainWindow()` do script às vezes mira a janela auxiliar (defeito de script da D1).
- Binário do benchmark = build anterior a dois ajustes só de texto/estilo nas Configurações.
- Não testados: apagar dados na desinstalação (apagaria os dados reais do João) e o aviso de falta do WebView2.
- Sem assinatura: SHA-256 ao lado só detecta corrupção; exe/instalador sem Authenticode (SmartScreen pode avisar).

## Distribuição pública — código aberto e GitHub Releases (2026-12-24/25)
Retomada pedida por João (prompt "executável para baixar, código aberto no GitHub e atualização pelo GitHub").
### Feito e verificado localmente
- [x] Visual Safari/Sequoia já estava aplicado desde a D1 (prints em `docs/prints/`); nada refeito.
- [x] **Código aberto:** `LICENSE` (MIT, João Victor (CamposDev) e colaboradores), `THIRD_PARTY_NOTICES.md` gerado por `scripts/gerar-avisos-terceiros.py` (149 crates, textos de licença dos pacotes; destaque adblock-rust MPL-2.0, SQLite, WebView2 SDK), `README.md`, `SECURITY.md`, `.gitignore` (sem exe/zip/perfil/chaves), `AGENTS.md` com regras de distribuição.
- [x] **Varredura antes do push:** sem tokens/chaves; caminhos pessoais (`C:\Users\<usuário>`) trocados por `$PSScriptRoot`/`%USERPROFILE%` em 7 arquivos; executáveis fora do Git; exe de release compilado com `--remap-path-prefix` (0 ocorrências do caminho pessoal no binário).
- [x] **Histórico público limpo:** o `master` local guarda todo o histórico M0–M5 (com executáveis antigos commitados e caminhos pessoais). O GitHub recebe a branch `main` nova, sem esse histórico, com commits no e-mail anônimo `DizzySFz@users.noreply.github.com`.
- [x] **Atualização pelo GitHub:** `aero-core/src/update.rs` (versão semântica, conferência da release oficial, `SHA256SUMS.txt`) + `aero-win/src/update_github.rs` (WinHTTP do Windows, sem crate de rede nova; só HTTPS, TLS 1.2/1.3, sem redirecionamento para HTTP, limites de tamanho). Configurações › Avançado: "Verificar atualizações" + "Verificar ao abrir" (ligado por padrão, desligável). Baixa só com clique, confere tamanho/MZ/SHA-256, relê do disco antes de executar, instala com o Inno e reabre (`/ABRIRAERO`). Portátil abre a página da release. Diagnóstico: `aero.exe --verificar-atualizacao [versão] [--baixar]`.
- [x] **Instalador** `Aero-Setup-x64.exe`: por usuário, pt-BR, licença MIT na tela, oferece baixar o WebView2 oficial (`go.microsoft.com/fwlink/p/?LinkId=2124703`, conferido: redireciona para `MicrosoftEdgeWebview2Setup.exe` da Microsoft) se faltar ou for < 120; registra o Aero em Aplicativos padrão (HKCU `StartMenuInternet`/`RegisteredApplications`, sem trocar o padrão); desinstalador limpa registro e pergunta sobre dados.
- [x] **Portátil** `Aero-Portable-x64.zip`: `aero-portatil.txt` liga perfil em `Perfil\` ao lado do exe.
- [x] **Versão única:** `scripts/definir-versao.ps1` (Cargo.toml + Cargo.lock); `build.rs` gera `versao.h` para o VERSIONINFO.
- [x] **Empacotamento reproduzível:** `scripts/empacotar.ps1` (testes → build `--locked` → instalador → ZIP → `SHA256SUMS.txt` → notas de `docs/modelo-notas-release.md` + `docs/novidades/vX.Y.Z.md`), o mesmo no PC e no Actions.
- [x] **GitHub Actions:** `.github/workflows/release.yml` (tag `v*.*.*` → testes, pacotes, release com os 3 arquivos; falha se faltar arquivo) e `ci.yml` (testes em push/PR). Actions fixadas por SHA (checkout v7.0.1, cache v6.1.0), permissões mínimas, Rust 1.100.1, só `github.token`.
- [x] Testes: `cargo test --workspace`: **39 passaram** (aero-core 36, aero-win 3). Novos: versão semântica, release simulada do GitHub (nova/igual/antiga, sem instalador, outro repositório, rascunho, URL desviada), SHA256SUMS certo/errado/incompleto.
- [x] Teste local dos pacotes (`scripts/teste-release.ps1` → `docs/teste-release-dados.json`): instalação silenciosa OK (versão 0.2.0, LICENSE e avisos instalados, registro de navegador, 0 serviços/tarefas, `NotSigned`); Google/GitHub/WhatsApp Web abriram e fecharam com 0 processos; portátil abriu com `Perfil\` ao lado e a pasta foi apagada sem sobras; desinstalação mantendo dados e apagando dados (dados reais do João em backup e restaurados: OK).
- [x] Consulta real à API do GitHub antes da release: respondeu 404 → "Nenhuma release publicada" (correto, repositório vazio).
- [x] Skills: usada `ultrapowers-dev:ci-cd` (Datatide, MIT, da sessão do Claude Code) para revisar o pipeline; criadas 6 skills locais em `.agents/skills/` (github-actions-build-windows, github-releases-atualizacao, empacotamento-portatil, licencas-open-source, testes-instalacao-atualizacao, seguranca-download-hash); `atualizacao-segura-perfil` atualizada.
### Falhou / não provado
- **YouTube no teste de pacote: o Aero saiu sozinho 1 vez** (sem salvar sessão = não foi fechamento normal; nenhum evento de travamento no Windows). Não reproduziu em 11 aberturas seguidas. Adicionado registro de pânico em `logs\ultimo-erro.txt` (só com log local ligado) para pegar evidência se voltar.
- Aviso de falta do WebView2 e o download do runtime pelo instalador: não exercitados (WebView2 instalado neste PC).
- SmartScreen: arquivos sem assinatura (`NotSigned`); o aviso real depende do download pelo navegador (marca da internet) e não foi observado por automação.
- **Proposta para João decidir (assinatura grátis):** SignPath Foundation assina projetos abertos de graça, mas o editor do certificado vira "SignPath Foundation", exige MFA, papéis de revisão/aprovação, aprovação manual de cada assinatura, política de privacidade (a verificação de atualização fala com o GitHub) e "reputação verificável"; aceitação é caso a caso (https://signpath.org/terms). Nada foi cadastrado.

## Pendente (decisões e testes de João)
- **Teste manual do M5 por João:** rodar `entregas/M5/aero-M5-v0.2.0-instalador.exe`, abrir pelo Menu Iniciar, usar Configurações › Avançado › "Atualizar de arquivo…" com `aero-M5-v0.2.0.exe` (o `.sha256` está ao lado: deve dizer "já é a versão instalada"), desinstalar por Configurações do Windows › Aplicativos.
- **Teste manual do M4 por João:** `https://expired.badssl.com/` com "Avançado › Continuar"; permitir localização com "Lembrar" e conferir em Configurações › Sites; trocar o tema do Windows com o Aero aberto.
- **Decisão de João:** chave Ed25519 de publicação (e/ou certificado Authenticode) e hospedagem de atualização online. Até lá a URL fica vazia e só o SHA-256 é conferido.
- **Melhorias possíveis:** abertura mais rápida (o Aero perde do Brave), criação preguiçosa de WebViews também no modo de 10 abas, Working Set com tudo carregado, miniaturas reais de abas.

- [x] `main` publicada; CI de testes passou no GitHub (run 51716016525). Tag `v0.2.0` enviada: o empacotamento passou no Actions, mas a etapa de conferência falhou por erro de sintaxe meu (`"Falta $n: ..."` é variável inválida no PowerShell); nenhuma release foi criada. Corrigido e todos os blocos do workflow passaram no analisador do PowerShell; republicado como `v0.2.1` (mesmo navegador), sem apagar a tag pública `v0.2.0`.

- [x] **Release publicada:** https://github.com/DizzySFz/Aero-Browser/releases/tag/v0.2.1 (Actions run 51717949140, todos os passos verdes). Arquivos baixados de novo e conferidos com `sha256sum -c`:
  - `Aero-Setup-x64.exe`: 3.975.249 bytes, `695bcc142b2ce4ac9674cb83ecf19c76e0896a9926371c187a9f95207dca2c8f`
  - `Aero-Portable-x64.zip`: 2.768.048 bytes, `a465b5b6be6212ef0d4c06bab37a23b016bb464583713e83de2e1ea8f618aedc`
  - `SHA256SUMS.txt`: 173 bytes
- [x] **Atualização real de ponta a ponta** (`scripts/teste-atualizacao-github.ps1` → `docs/teste-atualizacao-github-dados.json`): 0.1.9 instalada → aviso "Aero 0.2.1 disponível" apareceu sozinho ao abrir (print `docs/prints/atualizacao-disponivel.png`) → download da release oficial, SHA-256 conferido → instalador rodou com os parâmetros do botão → exe virou 0.2.1 na mesma pasta → o instalador reabriu o Aero 0.2.1 (processo filho do instalador, conferido à mão) → sessão e configuração com SHA-256 idênticos, a 0.2.1 reabriu as 2 abas da sessão → `--verificar-atualizacao` diz "Atualizado: em uso 0.2.1, publicada 0.2.1". Dados reais do João em backup e restaurados.
  - Limitação do teste: o hash do `aero.db` mudou porque o roteiro abriu o Aero (que grava histórico) depois de tirar a referência; favoritos não foram semeados à parte. Roteiro corrigido (referência logo antes de instalar; espera só o instalador, não o Aero reaberto). Não rodado de novo.
- [x] **Benchmark com o exe da release v0.2.1 x Brave 159.1.101.68** (`docs/benchmark-v0.2.1-dados.json`, 3 repetições). **Atenção: o PC estava com CPU a 100% no início (13% no fim)**, então os tempos de abertura desta rodada não são comparáveis; refazer com o PC parado.
  - 1 aba, memória privada somada: Aero **137,7 MB** x Brave 149,9 MB. Working set somado: Aero **438,1 MB** x Brave 386,1 MB (Aero perde). CPU parado: Aero 0,27% x Brave 1,54%.
  - Abertura 1 aba (crua): Aero 6864 / 6153 / 1122 ms; Brave 9007 / 961 / 975 ms. Mediana Aero 6153 x Brave 975 (Aero perde nesta rodada, sob carga).
  - 10 abas: privada Aero 326,1 x Brave 343,4 MB; com suspensão: working set Aero 592,8 x Brave 869,2 MB.
  - Fechamento: Aero fechou sozinho em 8 de 9 rodadas (1 rodada de 10 abas precisou forçar 11 processos); Brave pediu confirmação ao fechar 10 abas e precisou ser forçado.
- [x] **Benchmark refeito (2026-12-25, `docs/benchmark-v0.2.1-dados-pc-parado.json`)**, mesmo exe da release v0.2.1, Brave 159.1.101.68, 3 repetições. Carga antes de começar: 3–32% (amostras de 2 s); o script registrou 48% no início e 58% no fim (outras sessões e o Brave pessoal do João abertos; não fechados). Mais confiável que a rodada anterior, mas não é PC ocioso de laboratório.
  - **1 aba** (mediana): abertura Aero **1450 ms** x Brave **1060 ms** (Aero perde; crus Aero 2231/1450/1205, Brave 2123/976/1060). Memória privada Aero **137,3 MB** x Brave 168,7 MB (Aero ganha). Working set Aero 438,8 x Brave 399,4 MB (Aero perde). CPU parado Aero **0,16%** x Brave 1,60%.
  - **10 abas:** abertura Aero 2360 x Brave 1084 ms (Aero perde); privada Aero 328,5 x Brave 359,7 MB; working set Aero 950,6 x Brave 873,7 MB.
  - **10 abas com suspensão:** working set Aero **590,6** x Brave 874,1 MB; privada 330,6 x 359,2 MB.
  - Fechamento: Aero 9/9 sem forçar processo (0,7–2,4 s); Brave pediu confirmação ao fechar 10 abas e foi forçado nas 6 rodadas de 10 abas.
  - Metas do AGENTS.md: abertura < 1 s **não atingida** (1,45 s); < 150 MB com 1 aba **atingida só em memória privada** (137 MB), working set somado 439 MB **estoura**.
- Detalhe visual visto no print: a barra de rolagem da caixa de notas do aviso de atualização fica clara no tema escuro. Corrigir na próxima versão.
- SmartScreen: não observado por automação (download via curl não grava a marca da internet). Esperado: aviso "Editor desconhecido" porque os arquivos são `NotSigned`. Documentado no README e nas notas da release.

## Próximo passo exato
João baixa de https://github.com/DizzySFz/Aero-Browser/releases/latest e segue `docs/roteiro-teste-joao.md` (5 min), relatando com print. Em paralelo do lado técnico: corrigir a barra de rolagem clara do aviso de atualização e investigar a saída sozinha vista 1 vez no YouTube.
