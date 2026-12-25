# Relatório M0 — Fundação e prova de leveza (Aero v0.1.0)

**Data:** 2026-12-23
**Status do marco:** Concluído (com limitações medidas e documentadas honestamente abaixo)
**Executável entregue:** `entregas/M0/aero-M0-v0.1.0.exe` (`1,53 MB` / `1.599.488 bytes`, SHA-256: `C0178392FF11BB72E22F36975F87C1BF0360559219B42C9A8661A5A497424F41`)

## 1. Máquina e software de teste
- **SO:** Windows 11 (`10.0.26200.0`), 64 bits
- **CPU:** `Intel(R) Core(TM) i5-2400 CPU @ 3.10GHz` (4 núcleos / 4 threads)
- **RAM:** `15,89 GB`
- **WebView2 Runtime:** `159.0.4402.78`
- **Brave (comparação):** `159.1.101.68`
- **Toolchain instalada:** `rustc 1.100.1`, `cargo 1.100.1`, Visual Studio Build Tools 2022 (`VC++ 14.44.35207`) + Windows 11 SDK (`10.0.26100.0`)

## 2. Por que Rust é a casca e não o motor
Conforme especificado na seção 1 do projeto: construir um motor web completo compatível com Google, YouTube, Gmail, GitHub, WhatsApp Web e bancos exigiria anos de engenharia. O Aero usa **casca 100% própria em Rust** (janelas, controles nativos Win32 leves, roteamento de URLs e protocolo interno `aero://`) sobre o **WebView2 Runtime do sistema** via `wry 0.58.2` + `tao 0.38.0` + `webview2-com 0.39.1` + `windows 0.62`. Nenhum Chromium é embutido (daí o binário de **`1,53 MB`** com `WebView2LoaderStatic` embutido). O código está separado em `aero-core` (sem Win32/COM), `aero-platform` (traits preparados para WebKitGTK/Linux e feature opcional `servo-experimental`) e `aero-win` (camada Windows).

## 3. O que foi entregue no M0
- Workspace Cargo (`aero-core`, `aero-platform`, `aero-win`, `aero`) + `Cargo.lock` (`277` pacotes travados).
- `AGENTS.md` na raiz e **15 skills locais** em `.agents/skills/` (todas marcadas honestamente como locais em `STATE.md`, após busca sem retorno no Marketplace e sem skill oficial para Rust+WebView2).
- `docs/dependencias.md` com versões, licenças, função e alternativas das crates.
- Janela própria em pt-BR com barra nativa Win32 (Voltar, Avançar, Recarregar, barra de endereços com Enter/Escape/Ctrl+A, botão Ir), tema claro/escuro seguindo o Windows (`DWMWA_USE_IMMERSIVE_DARK_MODE` + tema do WebView2), suporte Per-Monitor DPI V2, ícone próprio multi-tamanho (`aero.ico`) e `VERSIONINFO` em pt-BR.
- Página interna `aero://nova-aba` servida localmente via protocolo customizado com CSP restritiva, sem notícias, sem propaganda, sem telemetria.
- Bloqueio de protocolos externos silenciosos (ex.: `mailto:`).
- Encerramento explícito do `ICoreWebView2Controller` + destruição da barra antes de sair.

## 4. Testes automatizados e fumaça
Resultado de `cargo test --workspace --offline`:
- `aero-core`: **5 passaram, 0 falharam** (`config_padrao_sem_telemetria_e_com_suspensao`, `busca_codifica_espacos_e_acentos`, `converte_urls_internas_para_exibicao`, `classifica_urls_dominios_internos_e_buscas`, `caminhos_isolados_a_partir_de_raiz`).
- `aero-platform`, `aero-win`, `aero`: 0 testes unitários neste marco, compilação limpa (2 avisos benignos de código morto reservado para M1/M4: `apply_palette` e `btn_hover`, e 1 aviso de `serde_json` reservado no workspace).

Teste de fumaça (`aero.exe --url aero://nova-aba --auto-close-ms 3000`, primeiro perfil virgem):
- `ExitCode: 0`, `HasExited: True`, primeiro carregamento frio em `2292 ms`, **`0` processos órfãos**.

## 5. Benchmark inicial Aero M0 vs Brave `159.1.101.68`
Dados crus completos em `docs/benchmark-m0-dados.json`.
- **URL externa comum usada nos dois:** `https://example.com/`
- **Página leve interna do Aero:** `aero://nova-aba`
- **Perfis:** limpos e isolados em `tmp-bench/`, sem extensões, sem conta.
- **Notas metodológicas honestas:**
  1. O script `benchmark-m0.ps1` tinha um erro de arredondamento em `[int](3/2)` no PowerShell (que pegava índice `2` em vez de `1`); o script já foi corrigido para `[math]::Floor($n/2)` e as **medianas abaixo foram calculadas manualmente a partir dos valores crus**.
  2. Na coleta de memória de 3 repetições, `aero_warm` rep 1, `brave_cold` rep 2 e `brave_warm` rep 1 retornaram `proc_count: 0` (falha transitória na coleta do PowerShell durante o fechamento/amostragem), produzindo CPU negativa nesses 3 registros. Esses 3 pontos não foram usados para mediana de RAM; os valores crus permaneceram no JSON.
  3. **Critério de abertura diferente:** Aero foi cronometrado até `PageLoadEvent::Finished` (página totalmente carregada); Brave foi cronometrado até `MainWindowHandle` + título não vazio (janela visível, podendo ainda estar terminando o carregamento).

### Tabela comparativa (valores crus e medianas reais)

| Cenário | Aero abertura (ms) | Brave abertura (ms) | Aero Working Set (MB) | Brave Working Set (MB) | Aero Private Bytes (MB) | Brave Private Bytes (MB) | Processos (Aero / Brave) |
|---|---:|---:|---:|---:|---:|---:|---:|
| **`aero://nova-aba` quente** | 596, 600, 615 (**med: 600**) | — | 310,58, 310,89, 315,49 (**med: 310,89**) | — | 93,19, 93,54, 94,04 (**med: 93,54**) | — | 7 / — |
| **`example.com` frio** | 817, 926, 1603 (**med: 926**) | 644, 659, 1924 (**med: 659**) | 312,03, 315,87, 323,47 (**med: 315,87**) | 407,51, 408,82 (**med*: 408,17**) | 97,71, 98,72, 100,00 (**med: 98,72**) | 171,57, 174,43 (**med*: 173,00**) | 7 / 7 |
| **`example.com` quente** | 663, 791, 1158 (**med: 791**) | 607, 669, 967 (**med: 669**) | 327,41, 329,65 (**med*: 328,53**) | 386,27, 454,05 (**med*: 420,16**) | 101,21, 102,36 (**med*: 101,79**) | 159,54, 187,55 (**med*: 173,55**) | 7 / 7–8 |

*\*Média/mediana de 2 execuções válidas devido à falha transitória de captura descrita na nota 2.*

### Amostra limpa isolada de CPU parada (60 segundos, `aero://nova-aba`)
- Início (`t = 6 s`): `7` processos, `WS = 314,47 MB`, `PM = 95,40 MB`, `CPU acumulada = 2,3125 s`
- Fim (`t = 66 s`): `7` processos, `WS = 317,73 MB`, `PM = 93,54 MB`, `CPU acumulada = 2,7344 s`
- **CPU média em 60 s parado (4 núcleos lógicos):** **`0,1758%`**
- Fechamento (`CloseMainWindow`): `ExitCode = 0`, **`0` processos órfãos**.

### Decomposição por processo (`aero://nova-aba`, rep 2 = `315,49 MB` WS / `93,54 MB` PM)
| Processo | Working Set (MB) | Private Bytes (MB) |
|---|---:|---:|
| `aero.exe` (casca Rust inteira) | **23,91** | **3,80** |
| `msedgewebview2.exe` (browser principal) | 113,27 | 31,07 |
| `msedgewebview2.exe` (GPU) | 63,87 | 19,76 |
| `msedgewebview2.exe` (renderer `aero://nova-aba`) | 51,57 | 19,03 |
| `msedgewebview2.exe` (network/utility) | 33,26 | 10,19 |
| `msedgewebview2.exe` (utility/storage) | 19,78 | 7,39 |
| `msedgewebview2.exe` (crashpad/aux) | 9,84 | 2,30 |
| **Total** | **315,49** | **93,54** |

### Onde o Aero ganhou e onde perdeu no M0
- **Ganhou (Private Bytes):** **`-71,8 MB` (`-41,4%`)** em `example.com` quente (`101,79 MB` vs `173,55 MB`).
- **Ganhou (Working Set):** **`-91,6 MB` (`-21,8%`)** em `example.com` quente (`328,53 MB` vs `420,16 MB`).
- **Ganhou (encerramento limpo):** **`0`** processos órfãos em todas as execuções do Aero (o Brave deixou `7–8` processos ainda vivos após `3 s` de `CloseMainWindow` nas repetições quentes 2 e 3).
- **Meta `< 150 MB` parado (`aero://nova-aba`):**
  - Em **Private Bytes (`93,54 MB`)**: **cumpre** o orçamento com folga.
  - Em **Working Set (`310,89 MB`)**: **não cumpre** — e a decomposição acima prova que a culpa é do piso de 6 processos do WebView2 Runtime (`~291,6 MB` WS compartilhados com o Windows), enquanto a casca Rust `aero.exe` inteira ocupa apenas `23,9 MB` WS e **`3,8 MB` Private Bytes**.
- **Perdeu / empatou (tempo de abertura em `example.com`):** Aero registrou `791 ms` quente vs `669 ms` do Brave (`+122 ms`), mas o Aero só marcou pronto após `PageLoadEvent::Finished` enquanto o Brave foi medido até a janela/título aparecer. Em `aero://nova-aba`, o Aero abriu totalmente em **`600 ms`** (`< 1 s`).

## 6. Skills usadas neste marco
- `arquitetura-rust-workspace`
- `webview2-com-ciclo-vida`
- `performance-memoria-processos`
- `testes-benchmark-brave`
- `design-ui-temas`
- `empacotamento-identidade-exe`
- `acessibilidade-ui-windows`

## 7. Roteiro rápido para João testar o M0
1. Dê duplo clique em `entregas/M0/aero-M0-v0.1.0.exe`.
2. Confirme que abre a tela **Aero** limpa (`aero://nova-aba`), no tema claro ou escuro do seu Windows.
3. Digite `example.com` na barra de endereços e tecle Enter; depois teste Voltar (`←`), Avançar (`→`) e Recarregar (`↻`).
4. Feche no `X` e confirme no Gerenciador de Tarefas que não ficou nenhum processo `aero.exe` aberto.
