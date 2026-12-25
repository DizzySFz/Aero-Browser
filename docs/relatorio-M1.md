# Relatório M1 — Navegador utilizável (Aero v0.1.0)

**Data:** 2026-12-23
**Status do marco:** Concluído (com as limitações honestas abaixo)
**Executável entregue:** `entregas/M1/aero-M1-v0.1.0.exe` (`2.789.888 bytes` / `2,66 MB`, SHA-256: `9181912D7933CB40A8BD9884F9EB5BAFB487DB2152C063F7D6EF7482ACFB526B`)

## 1. O que foi entregue neste marco
O M1 parte da base visual/funcional da entrega intermediária D1 (redesenho Safari/Sequoia) e fecha o que faltava para um navegador utilizável:

- **Múltiplas janelas independentes:** comando `new_window` (`Ctrl+N` na casca e nas páginas, item “Nova janela” no menu principal e atalho no HTML/Javascript) e nova opção `--new-window` (abre sem restaurar a sessão anterior). Cada janela roda em processo próprio (`aero.exe`), mantendo o mesmo perfil quando é uma janela normal e perfil temporário próprio quando é privada (`Ctrl+Shift+N` / `new_private_window` já existente). Fechar uma janela não encerra as demais.
- **Páginas de erro em pt-BR:** o WebView2 de conteúdo passou a escutar `NavigationCompleted` diretamente (`webview2-com`), separando sucesso de falha (o handler de page-load do `wry` disparava `Finished` também em falha). Falhas de DNS, conexão, timeout, reset, redirecionamento e certificado exibem o painel de erro próprio da casca, com título, descrição e botão “Tentar novamente” (`reload`). A tabela de mensagens fica em `aero-core/src/error_page.rs`, sem Win32/COM, testada unitariamente.
- **Zoom persistido por site:** `ShellCmd::Zoom` agora calcula o domínio via `site_host` (minúsculo, sem `www.`, apenas `http`/`https`) e salva `SitePermission.zoom_pct` em `dados.json` (exceto janela privada). Ao terminar o carregamento de uma página, o zoom salvo do domínio é reaplicado na aba (`TabLoaded`). Limites 50%–250%, reset em 100%.
- **Permissões por site na base:** `aero-core` ganhou `get_permission`/`set_permission`, valores padrão **“bloquear”** para câmera, microfone, localização, notificações e reprodução automática, além de `get_site_permission`, `set_site_permission`, `remove_site_permission`, `site_zoom` e `set_site_zoom` (usados pelo M3/M4).
- **Correção de robustez:** falha de navegação também gera `ReadyPing` (primeira tela utilizável), evitando que `--auto-close-ms` trave quando a URL inicial falha.

## 2. Testes e verificação
- **`cargo test --workspace --offline`:** `aero-core` **12 passaram, 0 falharam** (inclui `mensagens_em_pt_br_por_codigo`, `zoom_e_permissoes_por_site`, `converte_urls_internas_e_extrai_dominio` com `site_host`); demais crates 0 testes.
- **`node --check crates/aero/assets/shell.js`:** OK.
- **Build release offline:** OK (`2.789.888 bytes`).
- **Teste de fumaça — página de erro:** `aero.exe --url https://site-inexistente-aero.invalid/ --user-data-dir <temp> --theme claro --auto-close-ms 5000 --bench-ready-file ...` → `ready=1008 ms`, `ExitCode=0`, screenshot real em `docs/prints/m1-erro-pt-br.png` mostrando “Site não encontrado” em pt-BR com botão “Tentar novamente”.
- **Teste de fumaça — múltiplas janelas:** janela 1 normal + janela 2 com `--new-window --user-data-dir <mesmo perfil>` → as duas janelas `Window Class` existem e ficam vivas; fechar a janela 1 via `WM_CLOSE` encerra só ela e a janela 2 continua; ao fechar a janela 2, **0 processos `aero` restantes**.

## 3. Limitações e decisões honestas
- **Janela = processo próprio:** as janelas independentes não compartilham memória nem recebem sincronização instantânea de favoritos/histórico/abas entre si. Enquanto os dados ainda estão em `dados.json`, gravações simultâneas de duas janelas seguem “última gravação vence”; a migração para SQLite no M3 resolve a consistência concorrente. Não há benchmark M1 novo: os números de referência continuam os da D1 (`docs/benchmark-design-dados.json`), com as ressalvas lá registradas (Working Set acima de 150 MB, abertura mais lenta que o Brave).
- **Zoom por site:** só persiste em `http`/`https` e em janelas não privadas; páginas internas `aero://` e `about:blank` não têm zoom persistido. A reaplicação ocorre ao finalizar cada navegação; um zoom alterado antes do primeiro carregamento completo pode ser sobrescrito pelo valor salvo do domínio.
- **Páginas de erro:** o painel é único para a aba ativa; o estado de erro fica em memória (não é restaurado após fechar/reabrir o Aero). Erros HTTP 4xx/5xx não entram aqui (são respostas do servidor, não falhas de navegação).
- **Crates novas:** `adblock 0.14.0`, `rusqlite 0.44.0` (`bundled`), `sha2 0.11.3` e `ed25519-dalek 3.0.0` foram baixadas e declaradas no workspace/`aero-core` já preparando M2/M3/M5, mas **não são usadas pelo código do M1** (não entram no binário; o compilador emite aviso de dependência não usada). Função, licença, impacto e alternativa estão em `docs/dependencias.md`.
- **Validação manual completa de todos os atalhos/edge cases** não foi feita por um humano nesta sessão; os fluxos acima foram exercitados por testes unitários e fumaça automatizados, e o restante segue apoiado no que já foi capturado na D1 (`docs/prints/`).

## 4. Nota posterior (M2)
- O executável M1 acima tinha um defeito de visibilidade do conteúdo web: os WebViews de conteúdo eram criados com `.with_visible(false)` e o HWND contêiner do `wry` permanecia oculto (`controller.SetIsVisible(true)` não mostra o contêiner). Páginas internas e a página de erro em pt-BR funcionavam; sites reais apareciam em branco. Corrigido no M2 com `wv.set_visible(true/false)`; usar `entregas/M2/aero-M2-v0.1.0.exe` ou posterior.

## 5. Próximo marco
**M2:** integrar de verdade `adblock` (bloqueio de rede com listas offline embutidas + exceções por site + contagem real), suspensão agressiva `MemoryUsageTargetLevel=Low` e benchmark de 10 abas carregadas com suspensão.
