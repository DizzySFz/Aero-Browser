# Relatório M3 — Dados locais (SQLite), downloads próprios e cofre de senhas (Aero v0.1.0)

**Data:** 2026-12-24
**Status do marco:** Concluído (com as limitações e o que não foi clicado manualmente documentados honestamente abaixo)
**Executável entregue:** `entregas/M3/aero-M3-v0.1.0.exe` (`5.824.512 bytes` / `5,55 MB`, SHA-256: `712591A3B120C4650480A1755EF2210A4B35F43F3558FE49041188F84238E49B`)

## 1. O que foi entregue neste marco

### 1.1 Armazenamento SQLite versionado (`aero.db`)
- `crates/aero-core/src/storage.rs` adiciona `AeroDb` sobre `rusqlite 0.44.0` (SQLite embutido, modo WAL), com `PRAGMA user_version = 1`. Tabelas: `meta`, `bookmarks`, `reading_list`, `history`, `downloads`, `privacy_stats`, `site_permissions` e `vault_entries` (índice por domínio).
- **Migração única de `dados.json`:** na primeira abertura de um perfil antigo, `load_store_migrating_legacy` lê o JSON legado, grava tudo em uma transação no `aero.db` e renomeia o arquivo antigo para `dados.json.migrado` (backup). Nas aberturas seguintes, o SQLite é a fonte da verdade.
- `persist_store`/`persist_all` passaram a gravar no SQLite (transação de substituição do conjunto), incluindo favoritos, lista de leitura, histórico, downloads, estatísticas de privacidade, permissões/zoom por site e `next_id`. Os dados continuam no perfil local do usuário; nada é enviado para a rede.
- **Janela privada:** continua sem tocar o banco do perfil (`AeroDb` não é aberto e o cofre não é usado).

### 1.2 Importação de favoritos
- `crates/aero-core/src/import.rs` lê **HTML Netscape** (exportação de navegadores como Chrome/Edge/Firefox/Brave) e **JSON de favoritos do Chromium** (`roots` com `children`), com decodificação de entidades HTML e validação apenas de URLs `http`/`https`.
- Favoritos importados são adicionados ao SQLite sem duplicar URLs já existentes; o resumo informa adicionados, duplicados e inválidos.
- Interface: barra lateral **Favoritos → Importar** (oculto em janela privada) abre o seletor nativo de arquivo (`GetOpenFileNameW`, filtro HTML/JSON) e mostra um toast com o resultado.

### 1.3 Downloads próprios do Aero
- Manipulador próprio de `DownloadStarting` (`ICoreWebView2_4`) por aba de conteúdo, substituindo os manipuladores padrão do `wry`:
  - pasta padrão configurável em **Configurações › Geral › Pasta de downloads** (`Escolher pasta…` via `IFileOpenDialog` + `Padrão`), com fallback para a pasta Downloads real do Windows (`SHGetKnownFolderPath(FOLDERID_Downloads)`);
  - opção **Perguntar onde salvar** (desligada por padrão usa a pasta configurada; ligada abre o seletor nativo de salvar);
  - sanitização do nome do arquivo e nomes únicos (`arquivo (1).ext`) para não sobrescrever arquivos existentes;
  - marcação de extensões executáveis/perigosas (`.exe`, `.msi`, `.bat`, `.cmd`, `.scr`, `.ps1`, `.vbs`, `.js`) exibida como alerta na interface.
- Controle real por download via `ICoreWebView2DownloadOperation`: **Pausar**, **Retomar**, **Cancelar**, além de **Abrir** e **Pasta** (Explorer) para concluídos. O estado (`em-andamento`, `pausado`, `concluido`, `erro`, `cancelado`), bytes recebidos/total e barra de progresso são persistidos no SQLite e empurrados para a casca.
- **Pausa não é tratada como fim:** o evento `StateChanged` do WebView2 reporta `INTERRUPTED` com motivo `USER_PAUSED` ao pausar; o Aero mantém a operação viva nesse caso, marca `pausado` e só remove a operação do mapa em concluído/cancelado/erro real.
- Opção **Limpar lista de downloads ao fechar** (desligada por padrão) limpa só o histórico de downloads no SQLite; os arquivos baixados no disco são preservados (comportamento já existente agora persistido no banco).

### 1.4 Cofre de senhas com Windows DPAPI + confirmação
- `crates/aero-win/src/vault.rs`: criptografia/descriptografia com `CryptProtectData`/`CryptUnprotectData` (DPAPI do usuário atual + entropia fixa `AeroCofreDPAPI-v1`). O blob opaco é gravado em `vault_entries.blob`; **usuário e senha em texto puro nunca são gravados em JSON, SQLite ou log**. `VaultPayload` serializa usuário+senha em JSON apenas em memória, imediatamente antes de proteger com DPAPI.
- **Confirmação antes de revelar ou copiar:** `confirmar_identidade` pede `UserConsentVerifier` (Windows Hello/PIN) quando disponível; se o Hello não estiver configurado, abre o diálogo de segurança do Windows (`CredUIPromptForWindowsCredentialsW`) e valida a senha informada com `LogonUserW`. Se a conta não tiver senha utilizável (somente PIN) ou a validação falhar, a operação é negada — nunca libera a senha em caso de dúvida.
- Interface na barra lateral **Senhas** (o item some em janela privada): lista domínio/usuário, formulário **+ Adicionar** e, em cada entrada, botões de ícone com dica — **Mostrar senha** (chave; a senha fica visível num campo somente leitura por 20 s e depois some da tela), **Copiar senha** (ícone de editar/copiar; para a área de transferência do Windows, após a mesma confirmação) e **Excluir** (lixeira, com modal de confirmação). A senha revelada nunca volta no estado geral da casca: é enviada só no evento `vault_reveal` para aquele pedido.
- **Preenchimento automático e oferta de salvar (opt-in):**
  - `salvar_senhas_ativo` e `preencher_senhas_auto` continuam **desligados por padrão** e podem ser ligados em **Configurações › Senhas** (e o botão “Abrir Senhas” leva à barra lateral).
  - um script de inicialização `CONTENT_LOGIN_HOOK_JS` observa envios de formulários com campo de senha; em `https://`, no domínio exato (normalizado: minúsculas, sem `www.` e sem ponto final) e na aba não privada, o Aero emite `login_submit` → mostra o modal **“Salvar senha no Aero?”** com “Agora não” / “Salvar senha”. A senha só entra no cofre (DPAPI) se o usuário confirmar; o texto puro não é persistido em lugar nenhum.
  - ao terminar de carregar uma página `https://` em aba não privada, `TabLoaded` consulta o cofre pelo domínio exato e injeta `build_autofill_script` apenas se `preencher_senhas_auto` estiver ligado; o script compara `location.hostname` normalizado (sem `www.`) e preenche usuário/senha apenas no domínio exato. Em página de erro de certificado o preenchimento não ocorre (o gancho só roda em carregamento bem-sucedido; a regra é reforçada no M4).
  - o domínio é normalizado de forma consistente em todo o fluxo (`normalize_host` em `aero-core`): minúsculas, remove `www.` inicial, espaço e ponto final.

### 1.5 Correção de limpeza do perfil temporário privado
- O `tao 0.38` encerra o processo com `std::process::exit` ao sair do loop de eventos; por isso o código de limpeza que ficava depois de `platform.run` nunca executava e sobras de `aero-privado-*` podiam ficar em `%TEMP%`.
- Agora, ao fechar uma janela privada, o Aero fecha os WebViews e, se a pasta temporária ainda estiver presa por filhos do WebView2, dispara um auxiliar leve do próprio executável (`aero.exe --cleanup-dir <pasta>`, sem janela), que tenta apagar a pasta até os handles serem liberados e encerra em seguida. O auxiliar não cria WebView, janela nem perfil.

## 2. Testes e verificação

### 2.1 Automatizados
- **`cargo test --workspace --offline`:** **29 passaram, 0 falharam** (`aero-core`: 27, `aero-win`: 2, demais crates: 0). Entre os novos testes do M3:
  - `storage`: ida e volta SQLite (favoritos, leitura, histórico, downloads, privacidade, permissões/zoom, cofre), migração de `dados.json` com criação de `dados.json.migrado`, recusa de banco de versão futura;
  - `import`: parser Netscape HTML (incluindo entidades e pastas) e JSON Chromium, ignorando URLs inválidas, e deduplicação na importação;
  - `credentials`: normalização de host (incluindo `www.` e maiúsculas), correspondência exata de domínio e geração do script de autopreenchimento sem quebrar em domínio diferente;
  - `vault` (`aero-win`): `dpapi_protect`/`dpapi_unprotect` ida e volta e rejeição de blob adulterado.
- `node --check crates/aero/assets/shell.js`: OK.
- `cargo build --release --offline`: OK (aviso esperado de dependência ainda não usada `ed25519-dalek`, reservada para o M5).

### 2.2 Fumaça automatizada (`scripts/smoke-m3.ps1`, dados em `docs/smoke-m3-dados.json`)
Perfil temporário limpo por cenário, executando o binário release:

| Verificação | Resultado |
|---|---|
| Migração `dados.json` → `aero.db` | `ExitCode 0`; `aero.db` criado; `dados.json.migrado` criado; `dados.json` original renomeado; `PRAGMA user_version = 1`; 2 favoritos, 1 leitura, 2 histórico, 1 download, 1 estatística de privacidade migrados |
| Download real pela página local (`http://127.0.0.1:18765/auto.html`) | `ExitCode 0`; arquivo `teste-aero.bin` criado na pasta configurada com **1.048.576 bytes**; **SHA-256 igual ao do arquivo servido**; registro no SQLite com estado `concluido` e bytes `1048576/1048576`; 1 visita no histórico; **0 processos órfãos** |
| Limpar lista de downloads ao fechar | `ExitCode 0`; `downloads` no SQLite = 0; arquivo `teste-aero.bin` **preservado no disco**; **0 órfãos** |
| Janela privada | `ExitCode 0`; **0 novas pastas** `aero-privado-*` restantes em `%TEMP%` (limpeza pelo auxiliar) |
| Órfãos | `0` em todos os cenários |

### 2.3 Capturas reais (perfil de demonstração)
- Script `scripts/capture-m3.ps1` cria um perfil temporário, exercita a migração real de `dados.json` → `aero.db`, semeia o cofre com **blobs DPAPI reais do usuário atual** (senhas de demonstração geradas pelo script, gravadas apenas dentro do blob protegido) e captura a janela real em claro e escuro (pares lado a lado em `docs/prints/`):
  - `par-m3-senhas.png` (barra lateral Senhas com duas entradas do cofre e aviso de confirmação; privada não é usada nessa captura);
  - `par-m3-downloads.png` (estados concluído, baixando com barra, pausado com barra, falhou e cancelado, com botões Abrir/Pasta/Pausar/Cancelar/Retomar);
  - `par-m3-salvar-senha.png` (modal “Salvar senha no Aero?” disparado pelo comando real `propose_save_password`);
  - `par-m3-config-geral.png` (pasta de downloads configurável, pergunta onde salvar, limpar ao fechar);
  - `par-m3-config-senhas.png` (salvar senhas após login / cofre local, botão “Abrir Senhas”);
  - `par-m3-favoritos-importar.png` (botão Importar na barra lateral Favoritos).
- As capturas usam dados de demonstração inseridos por `scripts/seed-m3-vault.py`; não são senhas reais do usuário.

## 3. O que não foi validado manualmente nesta sessão (honestidade)
- **Diálogos interativos de identidade** (Windows Hello/PIN e `CredUIPromptForWindowsCredentialsW`) não foram acionados por automação — exigem interação humana. O código foi compilado e o caminho DPAPI foi testado; revelar/copiar uma senha real com confirmação precisa ser experimentado por João.
- **Cliques de interface** em Pausar/Retomar/Cancelar, Abrir/Pasta, escolher pasta de downloads, escolher imagem/arquivo, importar favoritos e salvar senha no modal não foram clicados por automação nesta sessão. O download real foi exercitado ponta a ponta; os estados visuais foram renderizados a partir do perfil de demonstração. A lógica de pausa/retomada segue o contrato do `ICoreWebView2DownloadOperation` e o tratamento específico de `USER_PAUSED` foi implementado, mas não houve clique humano para confirmar cada botão.
- O gancho de login é baseado em evento `submit` e heurística de campo `input[type=password]`; sites com login por etapas (usuário em uma tela, senha em outra), WebAuthn/passkeys, formulários dentro de iframes ou enviados sem evento `submit` (alguns SPAs) podem não ser detectados. O preenchimento automático idem. Só HTTPS é considerado; páginas com erro de certificado não recebem senha.
- A importação de favoritos cobre HTML Netscape e JSON Chromium; outros formatos (ex.: CSV, SQLite do Firefox) não são lidos.

## 4. Próximo marco
**M4:** aviso bloqueante próprio de certificado inválido (nunca ignorar em silêncio e nunca preencher senha em página com erro de certificado), permissões granulares por site persistidas e respeitadas no `ICoreWebView2PermissionRequested`, confirmação real de protocolos externos (com `avisar_protocolo_externo`), tema do Windows ao vivo, auditoria de acessibilidade/sem telemetria, testes, relatório, executável e commit.
