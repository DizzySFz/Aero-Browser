# Entrega intermediária D1 — Redesenho visual Safari/Sequoia (Aero v0.1.0-design)

**Data:** 2026-12-23  
**Status:** Entrega intermediária de design concluída e testada dentro do escopo abaixo. **Não é o M1 completo** e não substitui M1–M5; os motores completos de bloqueio, suspensão agressiva, senhas/DPAPI, importação e instalador continuam nos marcos seguintes.  
**Executável entregue:** `entregas/M1-design/aero-M1-design-v0.1.0.exe` (`2.397.696 bytes` / `2,29 MB`, SHA-256 `21BF6CA33993C40C803805E5EA00A7FA6E2546B59F781BC18404940B811C88ED`)

## 1. Ambiente verificado
- **SO:** Windows 11 (`10.0.26200.0`), 64 bits
- **CPU:** `Intel(R) Core(TM) i5-2400 CPU @ 3.10GHz` (4 núcleos / 4 threads)
- **RAM:** `15,89 GB`
- **Resolução capturada:** 1536×864, DPI 125% (janela Aero capturada em 1568×985 px físicos)
- **WebView2 Runtime:** `159.0.4402.78`
- **Brave (comparação):** `159.1.101.68`
- **Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, VS Build Tools 2022 (`VC++ 14.44.35207`) + Windows 11 SDK (`10.0.26100.0`)

## 2. Referências pesquisadas (Safari / macOS Sequoia)
Pesquisa feita em 2026-12-23 por busca e leitura de páginas públicas. As fontes foram usadas como **referência de organização, materiais e comportamento**, sem copiar código, ícones, fontes ou identidade da Apple. Os ícones do Aero são SVG próprios de traço e a fonte é `Segoe UI Variable Text` do Windows.

| Fonte | URL | O que foi usado como referência |
|---|---|---|
| Apple Newsroom — macOS Sequoia (10/06/2024) | https://www.apple.com/newsroom/2024/06/macos-sequoia-takes-productivity-and-intelligence-on-mac-to-new-heights/ | Anúncio do macOS Sequoia e do Safari 18 (leitor, destaques, vídeo em destaque) |
| Apple Developer HIG — Toolbars | https://developer.apple.com/design/human-interface-guidelines/toolbars | Barra de ferramentas enxuta, controles agrupados, menos fundos/tinta pesados |
| Apple Developer HIG — Materials | https://developer.apple.com/design/human-interface-guidelines/materials | Materiais translúcidos, blur/vibrancy e uso semântico de superfícies |
| Apple Developer HIG — Dark Mode | https://developer.apple.com/design/human-interface-guidelines/dark-mode | Contraste mínimo 4,5:1, fundos elevados para popovers/modais e suporte a claro/escuro |
| Apple Support — Customize your start page | https://support.apple.com/guide/safari/customize-your-start-page-ibrw01514823/mac | Página inicial com Favoritos, Frequentemente visitados, Lista de Leitura, Sugestões e imagem de fundo |
| Apple Support — Customize the Safari window | https://support.apple.com/guide/safari/customize-the-safari-window-ibrw1012/mac | Layout de abas Separado / Compacto / Vertical e personalização da barra |
| Apple Support — Change Tabs settings | https://support.apple.com/guide/safari/tabs-ibrw1045/27.0/mac/27 | Preferências de abas (layout separado ou compacto, abrir links em abas) |
| Apple Support — Group tabs / Edit Tab Groups | https://support.apple.com/guide/safari/group-tabs-ibrwa2d73908/mac | Visão geral de abas com miniaturas, grupos de abas e organização na barra lateral |
| Apple Support — Keyboard shortcuts and gestures | https://support.apple.com/guide/safari/keyboard-shortcuts-and-gestures-cpsh003/mac | Atalhos de abas (Ctrl+T/W/Shift+T, Ctrl+1–9 etc.) usados como base dos atalhos do Aero |

**O que foi deliberadamente adotado ou adaptado:** barra superior clara com semáforos próprios em CSS, campo de endereço em pílula, aba ativa integrada ao campo (layout compacto), barra lateral translúcida com seções, página inicial com cartões suaves, popovers arredondados com sombra, alternância claro/escuro e respeito a “Reduzir movimento”. **O que não foi copiado:** ícones SF Symbols, fontes SF Pro, imagens/artes da Apple, som/animações Liquid Glass e qualquer marca da Apple.

## 3. O que foi entregue nesta redesenho

### 3.1 Janela, barra e abas
- Janela **frameless própria** em Rust com cantos arredondados DWM, Mica quando disponível, borda/realce escuro e redimensionamento/snap nativos (`dwm_frame.rs`, `theme.rs`, `win_app.rs`).
- Controles de janela desenhados próprios no estilo semáforos (fechar/minimizar/maximizar), com alvo de clique e arraste por `WM_NCLBUTTONDOWN`/`HTCAPTION`.
- Tamanho inicial ajustado para caber na **área útil** do monitor (corrige corte em notebooks e telas com escala 125%/150%).
- Barra com voltar, avançar, recarregar, escudo de privacidade dentro do campo de endereço, compartilhar (copia link), nova aba, visão geral, menu e botões de downloads/configurações.
- **Layout compacto** (padrão): aba ativa vira o campo de endereço e as abas inativas ficam como chips ao lado. **Layout separado** disponível em Configurações › Abas.
- Abas: nova, fechar, **duplicar**, **fixar/desafixar**, **reordenar arrastando**, **reabrir última fechada** (`Ctrl+Shift+T`), menu de contexto próprio (Duplicar / Fixar / Fechar / Reabrir), contador de suspensão em abas inativas, título e URL atualizados.
- **Visão geral de abas** em overlay com busca, nova aba, fechar e seleção por cartão.
- **Janela privada** com tema escuro dedicado, chip “Privada”, avatar/hero próprio e perfil temporário apagado ao fechar (sem persistir histórico/favoritos/downloads).

### 3.2 Barra lateral translúcida
- Seções: **Favoritos**, **Lista de Leitura**, **Histórico**, **Grupos de Abas** (estado vazio honesto — grupos reais/sincronização não implementados), **Relatório de Privacidade**, **Downloads**, **Senhas** (estado honesto: cofre DPAPI chega no M3) e **Configurações**.
- Favoritos: filtro em tempo real, adicionar/editar/remover, abrir em nova aba, menu de contexto próprio.
- Lista de Leitura: filtros Todos / Não lidos / Lidos, marcar como lido, remover.
- Histórico: busca, filtro Hoje/Ontem/Semana/Todos, remover item e limpar histórico.
- Relatório de Privacidade: resumo real do que está ligado, contagem de rastreadores bloqueados armazenada no perfil (motor de bloqueio real é M2) e linha do tempo dos domínios visitados.

### 3.3 Página inicial
- Favoritos em grade de squircle, Frequentemente visitados, Lista de Leitura, Relatório de Privacidade e Abas recentes, cada seção ligável/desligável em **Personalizar página inicial**.
- Papéis de parede próprios: **Brisa**, **Noite**, **Neblina** e **Limpo**.
- **Imagem própria**: botão “Escolher imagem própria…” abre o seletor nativo do Windows (`GetOpenFileNameW`), valida extensão (JPG/PNG/WEBP/BMP) e tamanho (até 16 MB), salva em `perfil/wallpaper/parede.<ext>`, guarda apenas `custom:<arquivo>:<versão>` no `config.json` e serve a imagem pela rota local `http://aero-shell.localhost/wallpaper?f=...&v=...`. Em janela privada a escolha é recusada e a imagem não é salva.
- Sobre papel de parede próprio, o conteúdo fica dentro de um **painel translúcido com desfoque** (corrigido após screenshot mostrar pouco contraste em imagens escuras). O tema **Noite** usa variáveis locais escuras para manter legenda legível também no tema claro.

### 3.4 Configurações — 10 seções
1. **Geral:** abrir ao iniciar, página inicial, novas abas, perguntar onde salvar downloads (marcado M3), limpar downloads ao fechar.
2. **Abas:** layout Compacto/Separado, suspensão automática, tempo para dormir, permitir suspender abas fixadas.
3. **Preenchimento:** preferência de preenchimento de usuário/senha (cofre DPAPI M3); cartões/contatos explicitamente fora até existir cofre.
4. **Senhas:** preferência para o M3 e aviso explícito de que o Aero **ainda não salva senhas** nesta entrega.
5. **Busca:** motor padrão (DuckDuckGo, Google, Brave Search, Bing) e sugestões locais de favoritos/histórico sem rede.
6. **Segurança:** confirmação de protocolos externos e bloqueio de certificado HTTPS inválido (com aviso de implementação completa M4).
7. **Privacidade:** bloqueio de anúncios/rastreadores (motor adblock-rust no M2), limitar rastreamento entre sites, limpar histórico local.
8. **Sites:** zoom padrão, permissões negadas por padrão (controle granular M4).
9. **Extensões:** mensagem honesta de que extensões da Chrome Web Store não são suportadas.
10. **Avançado:** tema Sistema/Claro/Escuro, superfícies translúcidas, reduzir movimento, endereço completo, escala da fonte da casca, log local de diagnóstico; cartão de versão “Aero Browser v0.1.0 (Redesenho Sequoia)” com aviso de atualização online desligada.

### 3.5 Popovers, menus e diálogos
- **Menu principal** (…): nova aba, nova janela privada, reabrir aba fechada, adicionar favorito, salvar na Lista de Leitura, buscar na página (`Ctrl+F`), aumentar/diminuir zoom, alternar tema claro/escuro, downloads (`Ctrl+J`), configurações (`Ctrl+,`).
- **Downloads**: popover com progresso, tamanho, estado (concluído/baixando/falhou), alerta para executáveis perigosos, abrir arquivo/pasta via Explorer e “Abrir todos os downloads na barra lateral”. Downloads reais do WebView2 são capturados por `DownloadStarting`/`DownloadCompleted` e gravados no perfil (exceto janela privada).
- **Privacidade**: site/conexão (HTTPS/HTTP/interna), certificado, permissões (negadas por padrão), bloqueio do site, rastreadores, aviso de contexto externo, **Apagar dados do site** (limpa localStorage/sessionStorage/IndexedDB/caches e cookies do domínio ativo) e Relatório.
- **Personalizar página inicial**, **barra de busca na página** com contador, **menu de contexto** de aba/favorito, **modal de confirmação** de protocolo externo (demonstração visual), **toasts**.
- Correção de usabilidade: campo de endereço preserva texto/seleção enquanto está em foco; Enter navega; Escape fecha.

### 3.6 Tema, acessibilidade e privacidade
- Tema **Sistema/Claro/Escuro** aplicado na hora na casca e nas WebViews de conteúdo; capturas lado a lado claro/escuro em `docs/prints/`.
- `role="switch"`, `aria-checked`, `aria-label` em alternadores e botões de ícone; foco visível; respeito a `prefers-reduced-motion` e à opção “Reduzir movimento”; opção de desligar superfícies translúcidas/desfoque.
- Permissões de página (câmera/microfone/localização/notificação) **negadas por padrão** no handler do WebView2; links que abrem nova janela (`window.open`/`target=_blank`) são redirecionados para nova aba do Aero; sem telemetria.

### 3.7 Base funcional adicionada junto
- Atalhos dentro de páginas de conteúdo via script de inicialização (`Ctrl+T/W/L/F/R/J/,`, `Ctrl+Shift+T/L/O/N`, `Alt+←/→`, `Ctrl+±/0`, `F5`) encaminhados à casca.
- Busca na página via `window.find` do WebView2 com contagem por `innerText` (sem destaque próprio nem contagem em iframes — limitação real).
- Suspensão **básica** de abas inativas: `ICoreWebView2_3::TrySuspend` / `Resume` após o tempo configurado, respeitando abas fixadas/exceções e retomando ao ativar. O motor completo de economia de memória fica para o M2.
- Leitura de `config.json`/`dados.json` tolerante a BOM UTF-8 (arquivos salvos por editores do Windows não são mais ignorados silenciosamente).

## 4. Testes e verificação
- `cargo test --workspace --offline`: **10 passaram, 0 falharam** (`aero-core`; demais crates sem testes unitários próprios).
- `node --check crates/aero/assets/shell.js`: **OK**.
- Build release otimizado offline: **OK** (`target/release/aero.exe`, `2,29 MB`).
- Captura de telas: `scripts/capture-shots.ps1` corrigido (janela em primeiro plano via `SetWindowPos(HWND_TOPMOST)` + `ShowWindow`, retângulo DWM, JSON UTF-8 sem BOM e dados de demonstração). Foram gerados **44 arquivos** em `docs/prints/` (pares claro/escuro lado a lado + privada + papel de parede próprio).
- Teste de fumaça e benchmark: ver seções 5 e 6.

## 5. Benchmark de leveza — Aero (redesenho) vs Brave
Dados crus completos em `docs/benchmark-design-dados.json`; script em `scripts/benchmark-m1.ps1`. **3 repetições**, mesma máquina, mesma rede, perfis temporários limpos em `tmp-bench/`, URL externa comum `https://example.com/`, sem extensões e sem conta.

### Tabela comparativa (medianas de 3 execuções; valores crus no JSON)

| Cenário | Aero abertura (ms) | Brave abertura (ms) | Aero WS (MB) | Brave WS (MB) | Aero PM (MB) | Brave PM (MB) | Processos (Aero/Brave) |
|---|---:|---:|---:|---:|---:|---:|---:|
| **`aero://nova-aba` quente** | 695, 674, 662 — **med 674** | — | 337,46; 343,59; 346,77 — **med 343,59** | — | 111,25; 114,50; 113,74 — **med 113,74** | — | 7 / — |
| **`example.com` frio** | 1109, 1208, 1170 — **med 1170** | 1991, 667, 715 — **med 715** | 408,71; 408,16; 408,54 — **med 408,54** | 401,50; 406,64; 403,43 — **med 403,43** | 134,07; 132,77; 134,63 — **med 134,07** | 170,43; 172,14; 171,27 — **med 171,27** | 8 / 7 |
| **`example.com` quente** | 1008, 1023, 1026 — **med 1023** | 565, 715, 535 — **med 565** | 409,19; 422,04; 422,82 — **med 422,04** | 453,42; 423,08; 423,88 — **med 423,88** | 133,98; 136,46; 136,29 — **med 136,29** | 189,98; 188,42; 188,97 — **med 188,97** | 8 / 7–8 |
| **10 URLs (referência, ver nota 4)** | 1273, 985, 1394 — **med 1273** | 712, 896, 866 — **med 866** | 408,11; 424,07; 424,05 — **med 424,05** | 896,86; 931,52; 754,34 — **med 896,86** | 135,62; 139,14; 138,82 — **med 138,82** | 369,29; 376,80; 314,41 — **med 369,29** | 8 / 12–16 |

### CPU parada e fechamento
- **Aero `aero://nova-aba`, amostra de 60 s parado:** CPU média **`0,169%`** (4 núcleos lógicos; M0 foi `0,1758%`). WS/PM no fim: `337,46 MB` / `111,25 MB` (7 processos).
- **Amostras curtas de 5 s em `example.com` quente:** Aero mediana `0,391%` (0,625 / 0,234 / 0,391) vs Brave mediana `0,938%` (5,078 / 0,469 / 0,938). São amostras curtas e ruidosas; a amostra longa de 60 s do Aero é a referência mais confiável.
- **Fechamento limpo (teste separado no executável entregue, 2 repetições):** `WM_CLOSE` na janela real fechou `aero.exe` em `95 ms` e `66 ms`; **toda a árvore** (7 processos, incluindo `msedgewebview2.exe` filhos) desapareceu em `376 ms` e `316 ms`, com **`0` processos órfãos**. Encerramento por `--auto-close-ms 2500`: `ExitCode 0`, `0` processos `aero.exe` restantes.
- **Decomposição por processo (`aero://nova-aba`, rep 1 = 337,46 MB WS / 111,25 MB PM):** `aero.exe` `21,79 MB` WS / `3,64 MB` PM; 6 processos `msedgewebview2.exe` somam `315,67 MB` WS / `107,61 MB` PM (browser principal `105,85/27,28`, renderer `80,78/37,68`, GPU/outros conforme JSON).

### Onde o Aero ganhou e onde perdeu
- **Ganhou em Private Bytes (RAM privada):** em `example.com` quente, **`136,29 MB` vs `188,97 MB` do Brave = `-52,68 MB` (`-27,9%`)**. Em `example.com` frio: `134,07` vs `171,27 MB` (`-21,7%`).
- **Working Set em `example.com` quente:** `422,04` vs `423,88 MB` — **praticamente empatado** (`-1,84 MB`, `-0,4%`). O ganho grande de Working Set do M0 não se repetiu: o redesenho acrescentou uma WebView de casca mais pesada e efeitos de desfoque.
- **Perdeu em tempo de abertura:** em `example.com`, Aero `1023 ms` quente vs Brave `565 ms` (**`+458 ms`, ~1,8× mais lento**); frio `1170 ms` vs `715 ms` (**`+455 ms`**). Em `aero://nova-aba`, Aero abriu em **`674 ms`** (dentro da meta `< 1 s`). Ressalva metodológica: o Aero só reporta pronto após `PageLoadEvent::Finished` + `ReadyPing` da casca; o Brave é cronometrado até a janela/título aparecer — o número do Brave é otimista e o do Aero conservador.
- **Regressão vs M0 pelo redesenho:** `aero://nova-aba` subiu de `93,54 MB` PM / `310,89 MB` WS para `113,74 MB` PM / `343,59 MB` WS (`+20,2 MB` PM, `+32,7 MB` WS); `example.com` quente subiu de `101,79 MB` PM / `328,53 MB` WS para `136,29 MB` PM / `422,04 MB` WS (`+34,5 MB` PM, `+93,5 MB` WS). Causas prováveis: nova casca HTML/CSS/JS mais rica, painel translúcido com `backdrop-filter`, uma WebView de conteúdo por aba ativa e mais um processo renderer. O binário também cresceu de `1,53 MB` para `2,29 MB` (ativos embutidos e novo código Rust).
- **Meta `< 150 MB` parado (`aero://nova-aba`):** em **Private Bytes** (`113,74 MB`) **cumpre**; em **Working Set** (`343,59 MB`) **não cumpre**, novamente por causa do piso de 6 processos do WebView2 Runtime; a casca `aero.exe` sozinha usa `21,79 MB` WS / `3,64 MB` PM.

### Notas metodológicas honestas
1. **`orphan_count` no JSON do benchmark está inflado por um bug do próprio script:** a primeira versão contava os filhos imediatamente após a saída de `aero.exe`, antes de o WebView2 terminar o desligamento (por isso aparece `5–6`). O script foi corrigido (`AeroBenchWin.CloseMain` + espera de até 5 s pela árvore inteira) e o teste de fumaça separado acima, com espera correta, comprovou **`0` órfãos**. O campo antigo não deve ser usado como evidência.
2. O `CloseMainWindow()` do PowerShell às vezes escolhe a janela auxiliar `Tao Thread Event Target` em vez da janela `Window Class`; por isso o script corrigido envia `WM_CLOSE` diretamente à janela principal real.
3. O Brave manteve `7–16` processos vivos após `CloseMainWindow` + 4 s em várias execuções (comportamento de segundo plano do próprio Brave); o script os encerrou à força após contar.
4. **10 abas não é comparação equivalente:** o Aero abre abas em **carregamento preguiçoso** — apenas a aba ativa carrega; as outras 9 existem como abas leves até serem clicadas. O Brave carregou as 10 URLs. Portanto o número de 10 abas do Aero (`424,05 MB` WS / `138,82 MB` PM / 8 processos) demonstra o comportamento preguiçoso, **não** um ganho sobre 10 abas carregadas do Brave (`896,86 MB` WS / `369,29 MB` PM / 12–16 processos). O benchmark justo de 10 abas carregadas + suspensão ativa fica para M2/M5.
5. O benchmark foi rodado com a janela do Aero em primeiro plano e com o Brave de fundo do usuário aberto (não contabilizado: só a árvore do PID iniciado é medida). Isso pode adicionar ruído de CPU/RAM ao sistema.

## 6. Capturas de tela (claro × escuro)
Todos os arquivos estão em `docs/prints/`:
- `par-inicio.png` — página inicial lado a lado (claro × escuro)
- `par-sidebar.png` — barra lateral translúcida com todas as seções
- `par-config-geral.png`, `par-config-abas.png`, `par-config-privacidade.png`, `par-config-avancado.png` — 4 seções de configurações lado a lado (as 10 seções existem na navegação)
- `janela-privada.png` — janela privada
- `par-visao-geral.png` — visão geral de abas
- `par-privacidade.png` — painel de privacidade
- `par-downloads.png` — popover de downloads (com alerta de executável e progresso)
- `par-menu.png` — menu principal
- `par-personalizar.png` — personalizar página inicial
- `par-buscar.png` — barra de busca na página
- `par-confirmar.png` — confirmação de protocolo externo
- `par-menu-aba.png` — menu de contexto da aba
- `papel-de-parede-proprio.png` — imagem própria com painel translúcido
- Pares individuais: `inicio`, `sidebar`, `config-*`, `visao-geral`, `privacidade`, `downloads`, `menu`, `personalizar`, `buscar`, `confirmar`, `menu-aba` em `-claro.png` e `-escuro.png`.

**Honestidade sobre as capturas:** os dados de favoritos, histórico, lista de leitura, downloads e imagem de papel de parede são **dados de demonstração gerados pelo script** em perfil temporário, não dados reais de João. Os retratos de downloads são simulados no perfil de captura; o fluxo real de download foi implementado no Rust, mas não foi exercitado com um arquivo grande real nesta validação automática.

## 7. O que é real, o que está limitado e o que fica para os próximos marcos
### Real e funcionando nesta entrega
- Casca Rust própria, janela frameless DWM, abas com reordenar/fixar/duplicar/reabrir, visão geral, janela privada, barra lateral, página inicial, 10 seções de configurações, popovers, busca na página, zoom, tema claro/escuro/sistema, favoritos/lista de leitura/histórico com persistência JSON local, captura de downloads do WebView2, bloqueio de permissões, novos links em abas do Aero, papel de parede próprio via rota local, suspensão básica via `TrySuspend`.

### Limitado / não validado automaticamente (testar manualmente)
- O seletor nativo de imagem (`GetOpenFileNameW`) não foi clicado no teste automatizado; a rota `/wallpaper` e o painel foram validados por screenshot com arquivo de demonstração.
- Atalhos originados **de dentro de páginas web** foram implementados via script de inicialização, mas só os atalhos da casca foram vistos em execução; recomenda-se validar `Ctrl+F`, `Ctrl+T` etc. em uma página real.
- `DownloadStarting`/`DownloadCompleted`: código compilado; não houve um download real de ponta a ponta na validação.
- `TrySuspend`/`Resume`: implementado, não medido em execução longa nesta rodada (benchmark de 10 abas usa 8 s, abaixo do tempo mínimo de suspensão de 5 min).
- Busca na página usa `window.find` (sem destaque próprio, sem contagem em iframes).
- Troca de tema automática quando o Windows muda de claro/escuro **com o Aero aberto** não foi implementada; o tema “Sistema” é resolvido ao abrir e a troca manual em Configurações › Avançado é imediata.

### Fora do escopo desta entrega (permanece para M1–M5)
- **M1 completo:** múltiplas janelas independentes, páginas de erro em pt-BR, zoom persistido por site, revisão completa de atalhos/edge cases e polimento final de abas.
- **M2:** bloqueio real com `adblock-rust` + listas offline, suspensão agressiva `MemoryUsageTargetLevel=Low` e política de exceções, importação de listas, benchmark de 10 abas com suspensão ativa.
- **M3:** cofre de senhas DPAPI, preenchimento real, importação de favoritos/histórico, SQLite versionado, pausa/retomada de downloads, pasta configurável de downloads.
- **M4:** certificados com aviso bloqueante próprio, permissões granulares por site persistidas, confirmação real de protocolos externos (hoje o modal é demonstração), auditoria de acessibilidade completa, tema ao vivo do Windows.
- **M5:** instalador Inno Setup 7 com detecção WebView2, desinstalador limpo, atualização local verificada por hash/assinatura, hospedagem online (decisão futura de João), benchmark final completo.

## 8. Diferenças visuais restantes em relação ao Safari/macOS Sequoia
1. **Miniaturas da visão geral:** os cartões mostram monogramas/letras em gradiente, não capturas reais das páginas.
2. **Transparência:** as superfícies usam `backdrop-filter` CSS sobre o fundo do tema; não há vibrancy/blur nativo atrás de toda a janela (o DWM aplica Mica apenas onde o Windows suporta). Não é o “vidro” do macOS.
3. **Tipografia:** `Segoe UI Variable Text` do Windows, não SF Pro; hierarquia e pesos foram ajustados para compensar.
4. **Barra compacta:** a aba ativa ocupa o campo de endereço, mas as abas inativas continuam como chips separados fora do campo; o Safari integra mais suavemente dentro do próprio campo.
5. **Sem animações de morphing/Liquid Glass** nem transições elaboradas entre barra de ferramentas e conteúdo; apenas transições curtas de opacidade/transformação e respeito a redução de movimento.
6. **Menu bar do macOS não existe no Windows:** menus são popovers próprios ancorados na janela, não menus nativos do sistema.
7. **Sidebar:** sem Grupos de Abas reais, Shared with You, iCloud Tabs ou senhas desbloqueadas; os itens ausentes aparecem como estados vazios honestos.
8. **Ícones:** SVG próprios de traço, não SF Symbols; alguns detalhes (escudo, lupa, engrenagem) têm traço ligeiramente diferente do original.
9. **Recursos do Safari 18/26 ausentes por escopo:** Leitor redesenhado, Highlights/Apple Intelligence, Vídeo em destaque, perfis de Safari, sincronização e extensões.
10. **Sem blur dinâmico por trás de popovers:** popovers têm fundo quase opaco com sombra; não replicam o material translúcido do macOS.

## 9. Roteiro rápido para João testar
1. Dê duplo clique em `entregas/M1-design/aero-M1-design-v0.1.0.exe`.
2. Alterne o tema em **Configurações › Avançado** (Sistema/Claro/Escuro) ou pelo menu **… › Alternar tema claro/escuro**.
3. Abra o menu **…** e teste: nova aba (`Ctrl+T`), nova janela privada, buscar na página (`Ctrl+F`), downloads (`Ctrl+J`), configurações (`Ctrl+,`).
4. Clique com o botão direito em uma aba e em um favorito da barra lateral para ver os menus de contexto.
5. Na página inicial, clique no botão de ajustes no canto inferior direito, teste os papéis de parede e **Escolher imagem própria…** com uma imagem sua.
6. Abra `example.com`, digite algo em `Ctrl+F`, teste `Ctrl+W` fechar aba e `Ctrl+Shift+T` reabrir.
7. Feche a janela e confirme no Gerenciador de Tarefas que não sobrou nenhum `aero.exe` nem `msedgewebview2.exe` do Aero.
