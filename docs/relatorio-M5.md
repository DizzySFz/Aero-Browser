# Relatório M5 — Instalador, atualização verificada e benchmark final (2026-12-24)

## Entrega (`entregas/M5/`)
| Arquivo | Bytes | SHA-256 |
|---|---|---|
| `aero-M5-v0.2.0-instalador.exe` | 3.931.630 | `4FF01DA121D9D2A9FD1DD0FFB1C5C16C8E79FB87087A45FF8641230BFF5BE07E` |
| `aero-M5-v0.2.0.exe` (portátil, o mesmo que o instalador coloca) | 6.046.720 | `2AF317D6305C09A1E7DD5383CDB837ADAFCF8917B6C1EDCEC9D87DF481470C1D` |
| `aero-M5-v0.2.0.exe.sha256` (hash ao lado, usado pela atualização local) | 85 | — |

Versão sobe de `0.1.0` para `0.2.0` (Cargo + VERSIONINFO).

## O que foi feito

### 1. Instalador por usuário (Inno Setup 7, `installer/aero.iss`)
- Instala em `%LOCALAPPDATA%\Programs\Aero` **sem pedir administrador** (`PrivilegesRequired=lowest`), em pt-BR (`BrazilianPortuguese.isl`), só Windows 10 1809+ x64.
- Detecta o **WebView2 Runtime** pelas chaves oficiais `EdgeUpdate\Clients\{F3017226-…}` (`pv`) em HKLM (64/32 bits) e HKCU. Sem ele, explica e oferece abrir a página oficial da Microsoft; o instalador **não baixa nada sozinho**.
- Atalho no Menu Iniciar ("Aero" e "Aero — Janela privada"); atalho na área de trabalho opcional (desmarcado).
- Nenhum serviço, tarefa agendada ou processo em segundo plano.
- Desinstalador remove programa, atalhos, registro de desinstalação e sobras de atualização (`aero.old.exe`, `aero.update.tmp`). **Pergunta** se deve apagar os dados do usuário (favoritos, histórico, senhas, configurações); o padrão é **Não**. Em modo silencioso só apaga com `/APAGARDADOS`.

### 2. Atualização local verificada (sem servidor)
- Regra pura em `aero-core/src/update.rs`; troca de arquivo em `aero-win/src/update_apply.rs`.
- Configurações › Avançado › **"Atualizar de arquivo…"**: escolha o novo `aero.exe`; o arquivo `.sha256` precisa estar ao lado. O Aero confere tamanho, cabeçalho `MZ` e o **SHA-256**. Se houver chave pública embutida, também exige `.sig` **Ed25519** (`verify_strict`). Depois mostra arquivo, tamanho e hash e pede confirmação.
- A troca grava em `aero.update.tmp`, relê e reconfere o hash, renomeia o `aero.exe` em uso para `aero.old.exe` e coloca o novo; se algo falhar, desfaz. O `aero.old.exe` é apagado na próxima abertura.
- Linha de comando equivalente (usada no teste): `aero.exe --aplicar-atualizacao <arquivo>` (saída 0 = instalada, 2 = recusada).
- **Verificação online desligada**: `URL_ATUALIZACAO_ONLINE = ""`; nenhuma conexão própria. **Chave Ed25519 = nenhuma** (`CHAVE_PUBLICA_ATUALIZACAO = None`) até João decidir; a tela diz claramente que hoje só o SHA-256 é conferido.

### 3. Benchmark final Aero × Brave (`scripts/benchmark-m5.ps1` → `docs/benchmark-m5-dados.json`)
Mesmo PC, mesmas 10 páginas locais (sem rede externa), perfil limpo **a cada rodada**, 3 repetições, mesmo critério para os dois navegadores: abertura = até a janela mostrar o título da página; processos = todos cujo comando contém a pasta de perfil da rodada.

| Caso (mediana de 3) | Aero | Brave | Resultado |
|---|---|---|---|
| 1 aba — abertura | 1431 ms | 1250 ms | **Aero perde** (+181 ms) |
| 1 aba — memória privada | **137,37 MB** | 169,94 MB | Aero ganha (−19%) |
| 1 aba — Working Set | 437,29 MB | 404,07 MB | **Aero perde** (+8%) |
| 1 aba — CPU parado (20 s) | **0,10%** | 1,62% | Aero ganha |
| 10 abas carregadas — abertura | 2685 ms | 1276 ms | **Aero perde** (2,1×) |
| 10 abas — memória privada | **326,54 MB** | 342,22 MB | Aero ganha pouco (−5%) |
| 10 abas — Working Set | 950,36 MB | 858,30 MB | **Aero perde** (+11%) |
| 10 abas + 40 s (suspensão) — Working Set | **589,72 MB** | 873,19 MB | Aero ganha (−32%) |
| 10 abas + 40 s — memória privada | **330,32 MB** | 362,56 MB | Aero ganha (−9%) |
| 10 abas + 40 s — abertura | 4420 ms | 1132 ms | **Aero perde** (ver ponto fora da curva) |

Números crus (abertura ms / WS MB / PM MB):
- Aero 1 aba: 1549/437,29/139,19 · 1431/437,37/137,37 · 1420/436,14/136,41
- Brave 1 aba: 1466/404,07/169,94 · 1004/406,52/173,26 · 1250/398,38/165,09
- Aero 10 abas: 3721/970,16/333,53 · 2521/950,06/326,54 · 2685/950,36/326,18
- Brave 10 abas: 1276/858,30/341,67 · 1214/876,45/361,41 · 1468/857,07/342,22
- Aero 10 + suspensão: 3153/591,68/332,39 · 4420/586,50/326,59 · **25126**/589,72/330,32
- Brave 10 + 40 s: 1061/874,11/363,30 · 1368/865,29/357,39 · 1132/873,19/362,56

Leitura honesta:
- O Aero **abre mais devagar** que o Brave em todos os casos. Com 10 abas a diferença é grande, porque `--eager-tabs` cria 10 WebViews de uma vez.
- O Aero usa **menos memória privada** e **muito menos CPU parado**, mas **mais Working Set** com tudo carregado. A suspensão é onde o Aero ganha claramente (−32% WS após 40 s; o Brave não suspendeu nada nesse tempo).
- Meta "< 150 MB parado com 1 aba": **cumprida em memória privada (137 MB), não cumprida em Working Set (437 MB)**, como desde a D1 (piso de processos do WebView2).

## Testes
- `cargo test --workspace --offline`: **36 passaram, 0 falharam** (`aero-core` 33, `aero-win` 3). Novos: hash e formatos de `.sha256`; recusa por hash errado, falta de hash, arquivo não-PE e tamanho; Ed25519 obrigatória com chave (assinatura certa, hex, ausente, de outra chave); troca real de arquivo com recusa, aceite, mesma versão e limpeza.
- `node --check shell.js` OK; build release sem avisos.
- **Instalador** (`scripts/teste-instalador-m5.ps1` → `docs/teste-instalador-m5-dados.json`, no instalador final), todos OK:
  - instalação silenciosa por usuário: código 0, versão 0.2.0, desinstalador em HKCU, atalho no Menu Iniciar, 0 serviços, 0 tarefas;
  - Aero instalado abriu e fechou sozinho, 0 processos restantes; apagou `aero.old.exe` ao abrir;
  - atualização sem `.sha256` → recusada (exe intacto); hash errado → recusada (exe intacto); hash certo → instalada, antigo guardado;
  - desinstalação: código 0, pasta removida sem sobras, registro e atalho removidos, 0 processos.
- **Fechamento limpo com 10 abas** (`docs/fechamento-m5-dados.json`): `WM_CLOSE` na janela real → os 17 processos encerraram em 3339/616/759 ms, 0 restantes.
- Captura: `docs/prints/m5-config-atualizacao.png` (Configurações › Avançado) e `docs/prints/m5-brave-fechar-0.png` (diálogo do Brave).

## Onde não está provado / limitações (honesto)
- **Máquina carregada durante o benchmark.** Uma VirtualBox e automação de navegador de outra sessão estavam rodando; a carga da CPU variou de 12% a 100% (27% no início, 68% no fim). Os números de abertura são os mais afetados. O ponto de **25.126 ms** (Aero, 10 abas + suspensão, rodada 3) é fora da curva e coincidiu com essa carga.
- **3 tentativas inválidas refeitas.** Nelas a janela (do Aero em 2, do Brave em 1) foi fechada **por fora** antes da medição. O Aero gravou a sessão, o que só acontece em fechamento normal, então não foi travamento. A origem não foi identificada. As tentativas estão em `tentativas_invalidas` no JSON.
- **Fechamento no benchmark não é comparável.**
  - O Brave pede "Fechar todas as guias?" com várias abas (provado por captura), por isso foi forçado nos casos de 10 abas.
  - No Aero, o fechamento pelo script falhou em 2 rodadas porque `CloseMainWindow()` às vezes escolhe a janela auxiliar oculta (defeito de script já registrado na D1). O teste dedicado acima, com `WM_CLOSE` na janela real, mostra fechamento limpo.
- O binário medido no benchmark é o build anterior a dois ajustes só de texto e estilo na tela de Configurações (botão sem quebra; cartão "v0.1.0" antigo removido). O código de navegação é o mesmo.
- Remoção de dados no desinstalador (`/APAGARDADOS` ou "Sim") **não foi testada**: apagaria a pasta real `%LOCALAPPDATA%\ProjetoAero` do João.
- Diálogo de falta do WebView2 não exercitado (o WebView2 está instalado neste PC).
- Sem assinatura: o SHA-256 ao lado só detecta corrupção; quem troca o exe também pode trocar o `.sha256`. A proteção de autoria depende da chave Ed25519 ou do certificado Authenticode, que são decisão de João. O instalador e o exe não são assinados, então o Windows SmartScreen pode avisar na primeira execução.

## Dependências
Nenhuma crate nova baixada. `sha2 0.11.3` e `ed25519-dalek 3.0.0` (registradas desde o M1) passaram a ser usadas; detalhes em `docs/dependencias.md`. Executável: `5.930.496` (M4) → `6.046.720 bytes`.
