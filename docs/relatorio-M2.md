# Relatório M2 — Bloqueio real e suspensão agressiva (Aero v0.1.0)

**Data:** 2026-12-23
**Status do marco:** Concluído (com as limitações medidas e documentadas honestamente abaixo)
**Executável entregue:** `entregas/M2/aero-M2-v0.1.0.exe` (`4.433.408 bytes` / `4,23 MB`, SHA-256: `0E0AF4C3D9F5FD46EE5E5DAF1B6A879D4D9350280D34B86E9353804D774800BB`)

## 1. O que foi entregue neste marco

### 1.1 Motor de bloqueio real (`adblock 0.14.0`)
- `crates/aero-core/src/blocker.rs` integra o motor real `adblock` (adblock-rust) com uma **lista offline embutida** no binário (`crates/aero-core/src/adblock-offline.txt`, 106 regras: 76 de rede + 30 cosméticas). Nenhuma lista é baixada da internet nem atualizada em segundo plano.
- **Bloqueio de rede no WebView2:** `ensure_content_tab` registra `WebResourceRequested` (`ICoreWebView2_2::Environment` + `CreateWebResourceResponse`) e `AddWebResourceRequestedFilter("*", COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)` em cada aba de conteúdo. Cada requisição tem o tipo mapeado (`document`, `stylesheet`, `image`, `media`, `font`, `script`, `xmlhttprequest`, `fetch`, `websocket`, `ping`, `other`), a origem calculada pelo domínio da aba e é consultada no motor `AdBlocker::deve_bloquear`. Quando a regra manda bloquear, o Aero responde `403` vazio (“Bloqueado pelo Aero”).
- **Exceções e liga/desliga por site:** respeita `bloqueio_ativo` e `excecoes_bloqueio` via `AeroConfig::is_blocker_enabled_for(domain)` (já existentes na configuração e na tela de Privacidade). Páginas `aero://`/`about:` não são interceptadas.
- **Contagem real e persistida:** cada bloqueio emite `AppEvent::Blocked`, incrementa `TabSummary.blocked_count` (limpo ao navegar/reload) e grava `privacy_stats` por domínio em `dados.json` (exceto janela privada). A atualização para a casca é limitada a cada 350 ms para não inundar o IPC. Com isso o selo de escudo da barra de endereço, o relatório de privacidade e o `total_blocked()` passam a usar números reais do motor.
- **Filtragem cosmética:** ao final de cada navegação bem-sucedida (`TabLoaded`), o Aero consulta `Engine::url_cosmetic_resources` + `Engine::hidden_class_id_selectors` e injeta um `<style id="aero-cosmetic">` com `display: none !important` para os seletores da lista offline (mais scriptlets, se a lista vier a usar). O CSS é serializado em JSON e escapado antes da injeção.

### 1.2 Suspensão agressiva com exceções
- **`ICoreWebView2_19::SetMemoryUsageTargetLevel`:** abas de fundo elegíveis (não ativas, não fixadas quando `suspender_fixadas=false`, fora de `excecoes_suspensao`) recebem `COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW`; a aba ativa volta para `NORMAL`.
- **`TrySuspend`/`Resume` (já existente) agora com fallback:** se `TrySuspend` falhar ou a interface `ICoreWebView2_3` não estiver disponível, o Aero aplica o alvo `LOW` como fallback documentado (`AppEvent::SuspendDone { ok: false }`). No despertar (clique na aba), `Resume` + alvo `NORMAL`.
- **Exceções reais verificadas a cada ciclo de 2 s:**
  - **áudio/vídeo em reprodução:** consulta `ICoreWebView2_8::IsDocumentPlayingAudio` nas abas de fundo antes de suspender; aba tocando áudio não é candidata;
  - **download ativo:** se existe qualquer download `em-andamento`, a suspensão automática não roda naquele ciclo;
  - **abas fixadas / exceções do usuário:** `TabSummary::can_auto_suspend` (já existente).
- **Flags apenas de benchmark (não aparecem na interface):** `--eager-tabs` carrega também as abas extras em segundo plano (o padrão continua preguiçoso), `--bench-suspend-sec N` reduz só neste processo o limite de inatividade para suspensão e `--bench-no-suspend` desliga a suspensão neste processo para comparação. Usados por `scripts/benchmark-m2.ps1`.

### 1.3 Correção crítica de visibilidade do conteúdo
- **Defeito encontrado e corrigido:** os WebViews de conteúdo eram criados com `.with_visible(false)`; o `wry 0.58.2` cria o HWND contêiner **sem `WS_VISIBLE`** nesse caso. O código chamava apenas `controller.SetIsVisible(true)`, que mostra o conteúdo dentro do WebView2 mas **não mostra o HWND contêiner** — na prática, páginas web ficavam invisíveis (área em branco/cinza) atrás da casca de janela inteira. A correção troca para `wv.set_visible(true/false)` (mostra/esconde o HWND contêiner e o conteúdo) em `apply_layout` e `hide_all_content`.
- Esse defeito já estava presente na entrega intermediária D1 e no executável M1 (`entregas/M1/aero-M1-v0.1.0.exe`); o M1 tinha sido validado apenas com páginas internas e a página de erro em pt-BR. **O executável M2 corrige o problema e substitui o M1 para uso real.**
- Capturas de tela passaram a chamar `SetProcessDPIAware` antes de capturar (sem isso, em tela 125% o PowerShell capturava só os primeiros 1254 px físicos da janela de 1568 px, cortando o lado direito); `docs/prints/m2-bloqueio.png` mostra a janela inteira em `1568x985`.

## 2. Testes e verificação

### 2.1 Automatizados
- **`cargo test --workspace --offline`:** **16 passaram, 0 falharam** em `aero-core` (os demais crates têm 0 testes). Inclui os novos testes do M2:
  - `blocker::tests::bloqueia_rastreadores_conhecidos_e_libera_site_normal` — `google-analytics.com`, `googletagmanager.com`, `googleads.g.doubleclick.net` bloqueados; `cdn.exemplo.com/app.js` e documento `example.com` liberados; total de regras > 30.
  - `blocker::tests::cosmetico_oculta_seletores_da_lista` — script cosmético contém `aero-cosmetic`, seletores da lista, e **não** contém `body` nem `.card` (não esconde conteúdo geral).
  - `blocker::tests::excecao_documento_evita_bloqueio_de_rede` — exceção `@@||example.com^$document` respeitada.
  - `data::tests::registra_bloqueios_por_dominio` — contagem por domínio, soma em `total_blocked()`, domínio vazio ignorado.
- **`node --check crates/aero/assets/shell.js`:** OK (textos da casca atualizados para refletir o motor real e a suspensão).

### 2.2 Fumaça visual (página local)
- Página local `http://127.0.0.1/.../teste.html` com 3 scripts de rastreadores conhecidos (`google-analytics.com/analytics.js`, `googletagmanager.com/gtm.js`, `connect.facebook.net/signals/config/...`) e dois blocos coloridos de anúncio (`.ad-banner` vermelho e `.adsbygoogle` roxo).
- Resultado real: **3 requisições bloqueadas** persistidas em `dados.json` (`privacy_stats: 127.0.0.1 = 3`), selo de escudo da barra mostrando **3**, os dois blocos coloridos **ausentes** da página e o conteúdo em pt-BR exibido corretamente. Evidência: `docs/prints/m2-bloqueio.png`.

### 2.3 Benchmark de 10 abas carregadas + suspensão
Harness: `scripts/benchmark-m2.ps1`, dados brutos em `docs/benchmark-m2-dados.json`. Perfil temporário limpo por rodada, 3 repetições por cenário, mesma máquina (Windows 11 26200, i5-2400 3.10 GHz, 15,89 GB RAM, WebView2 159.0.4402.78, tela 125%), página local servida por `python -m http.server`; espera de 14 s após o “pronto”; Working Set e Private Bytes somados de **todos** os processos da árvore (`aero.exe` + filhos `msedgewebview2`); `dados.json` lido só depois de fechar via `WM_CLOSE` na janela real.

| Cenário (mediana de 3) | Abertura (ms) | Working Set (MB) | Private Bytes (MB) | Processos | Bloqueados | Histórico | Órfãos |
|---|---|---|---|---|---|---|---|
| 1 aba ativa (mesma página) | **1.052** | **402,48** | **130,97** | 8 | 3 | 1 | 0 |
| 10 abas carregadas, sem suspensão | **2.149** | **882,04** | **312,59** | 17 | 30 | 10 | 0 |
| 10 abas carregadas, com suspensão | **2.162** | **633,99** | **313,46** | 17 | 30 | 10 | 0 |

Números crus (abertura ms / WS MB / PM MB):
- **1 aba:** `1052 / 402,48 / 130,12`; `1105 / 402,42 / 132,15`; `1007 / 403,55 / 130,97`.
- **10 abas sem suspensão:** `2099 / 882,04 / 311,68`; `2149 / 884,49 / 312,59`; `2335 / 880,94 / 313,57`.
- **10 abas com suspensão:** `2241 / 633,99 / 319,70`; `2162 / 637,25 / 313,46`; `2121 / 630,02 / 310,59`.

**Leitura honesta dos números:**
- A suspensão reduziu o Working Set mediano das 10 abas em **248,05 MB (−28,1%)** (`882,04 → 633,99 MB`), mas **não reduziu Private Bytes** (`312,59 → 313,46 MB`). Por processo, nas 9 abas de fundo suspensas o Working Set caiu de ~`45,7 MB` para ~`15,9–16,0 MB` cada (uma ficou em `29,59 MB`), enquanto Private Bytes ficou em ~`17,3–18,4 MB` por renderizador.
- **Orçamento de leveza:** `1 aba` tem Private Bytes `130,97 MB` (dentro de `< 150 MB`), mas Working Set `402,48 MB` (acima do orçamento; o piso de processos WebView2 do sistema domina). As 10 abas (633,99 MB WS com suspensão / 313,46 MB PM) ficam acima de 150 MB em ambos os critérios.
- **Abertura:** 10 abas carregadas levam ~2,15–2,16 s (acima da meta `< 1 s`); 1 aba local com scripts bloqueados ficou em 1.052 ms de mediana (`1.007–1.105 ms`), levemente acima de 1 s. Os números não são comparáveis aos `674 ms` de `aero://nova-aba` da D1 (página interna sem rede). O comparativo justo com o Brave para 10 abas carregadas + suspensão fica para o benchmark final do M5.
- **Fechamento:** todas as rodadas fecharam com `0` processos órfãos; `WM_CLOSE` na janela real encerrou a árvore em ~`106–219 ms`.

## 3. Limitações e decisões honestas
- **Lista offline compacta:** 106 regras próprias (76 de rede + 30 cosméticas) cobrindo rastreadores/anúncios muito comuns. Não é a EasyList completa; sites complexos continuarão exibindo anúncios não cobertos e alguns bloqueios podem quebrar funcionalidades (ex.: scripts de terceiros necessários). O usuário pode desligar o bloqueio globalmente ou por domínio via `excecoes_bloqueio` (a tela de Privacidade já tem o interruptor global; edição visual da lista de exceções por site ainda não tem UI dedicada — fica para polimento/M3/M4).
- **Filtragem cosmética genérica:** os seletores genéricos são consultados apenas contra a lista fixa de 35 classes/ids comuns (`GENERICOS_CLASSES`/`GENERICOS_IDS` em `blocker.rs`), não contra todas as classes do DOM da página. Regras de domínio específico e filtros procedurais da lista não são usados (a lista offline atual não os contém). `generichide` é respeitado.
- **Cobertura de rede:** o bloqueio age apenas sobre requisições que passam pelo evento `WebResourceRequested` do WebView2; WebSockets e alguns recursos internos do navegador podem não ser interceptados. Páginas `aero://` e a própria casca não são filtradas. Respostas bloqueadas são `403` vazio (sem página de explicação por recurso).
- **Privacidade em janela privada:** bloqueios continuam funcionando, mas não são gravados em `dados.json` nem exibidos no relatório persistente (o contador da aba ainda incrementa em memória).
- **Suspensão:** `TrySuspend` congela/throttla o renderizador, mas os processos `msedgewebview2` continuam existindo; a maior economia é de Working Set. O alvo `LOW` depende de `ICoreWebView2_19` (WebView2 159 presente nesta máquina); em runtime mais antigo o fallback fica sem efeito. Uma aba suspensa só muda para o estado “Suspenso” na interface após o callback de `TrySuspend`; se a página estiver tocando áudio no momento da checagem, ela não suspende. O limite de inatividade configurável é em minutos (padrão 5); o limite de 2 s só é usado pelo flag de benchmark.
- **Sem benchmark contra o Brave neste marco:** o M2 mediu o efeito interno da suspensão e do bloqueio; a comparação justa Aero × Brave (mesmos sites, 10 abas carregadas, perfis limpos) segue para o M5, como manda o método.
- **Validação manual humana:** os fluxos foram exercitados por testes unitários, fumaça automatizada e captura real; não houve navegação manual humana prolongada em sites reais de terceiros nesta sessão.

## 4. Próximo marco
**M3:** armazenamento SQLite versionado com migração de `dados.json`, importação de favoritos HTML/Chromium, downloads com pausa/retomada/cancelar, cofre de senhas com DPAPI e preenchimento no domínio exato.
