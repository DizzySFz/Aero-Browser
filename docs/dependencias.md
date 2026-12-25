# Dependências (Crates) do Aero

Registro obrigatório de cada crate adicionada ao projeto, com versão verificada no `crates.io`, licença, função, impacto aproximado e alternativa considerada.

| Crate | Versão fixada | Licença | Marco | Para que serve | Impacto aproximado | Alternativa considerada |
|---|---|---|---|---|---|---|
| `tao` | `0.38.0` | `Apache-2.0` | M0 | Janela e loop de eventos multiplataforma | Baixo (~1 MB binário) | `winit` (`wry` integra nativamente com `tao`) |
| `wry` | `0.58.2` | `Apache-2.0 OR MIT` | M0 | Abstração de webview sobre WebView2 (Windows) e futuro WebKitGTK (Linux) | Baixo-médio (~1,5 MB) | Win32/WebView2 puro (perderia abstração de porte futuro) |
| `webview2-com` | `0.39.1` | `MIT` | M0 | APIs COM diretas do WebView2 (suspensão, permissões, downloads, cert) | Baixo (wrapper COM fino) | Somente `wry` (insuficiente para navegador completo) |
| `windows` | `0.62` | `MIT OR Apache-2.0` | M0 | Win32, COM, DWM, DPI, UI nativa da casca e DPAPI (alinhado ao `^0.62` de `wry`/`tao`/`webview2-com`) | Baixo-médio (somente features habilitadas) | `windows-sys` (sem abstração COM necessária para WebView2) |
| `serde` | `1.0.230` | `MIT OR Apache-2.0` | M0 | Serialização de configurações e sessão | Baixo | Parser manual (frágil) |
| `serde_json` | `1.0.157` | `MIT OR Apache-2.0` | M0 | Leitura/escrita de JSON de configuração, sessão e listas | Baixo | TOML (JSON facilita troca com JS interno `aero://`) |
| `url` | `2.5.9` | `MIT OR Apache-2.0` | M0 | Parsing, normalização e comparação segura de URLs/origens | Baixo | Parsing por string (inseguro) |
| `directories` | `6.0.0` | `MIT OR Apache-2.0` | M0 | Localização padrão de pastas do perfil do usuário | Mínimo | `std::env::var` (menos portável) |
| `anyhow` | `1.0.105` | `MIT OR Apache-2.0` | M0 | Propagação de erros com contexto em pt-BR | Mínimo | `thiserror` apenas (reservado para libs onde fizer sentido) |
| `tracing` | `0.1.45` | `MIT` | M0 | Log local estruturado opcional (zero telemetria) | Mínimo | `eprintln!` (não persiste sem console) |
| `tracing-subscriber` | `0.3.24` | `MIT` | M0 | Gravação de log local opcional quando ativado | Baixo | `env_logger` (menos estruturado) |

## Atualização da entrega de redesenho visual (2026-12-23)
- **Nenhuma crate nova foi adicionada** ao workspace desde o M0.
- A crate já existente `windows 0.62` ganhou duas features Win32 em `crates/aero-win/Cargo.toml`:
  - `Win32_UI_Controls_Dialogs`: seletor nativo de arquivo (`GetOpenFileNameW`) para escolher imagem própria de papel de parede da nova aba (sem adicionar `rfd` agora; impacto apenas de link dinâmico `comdlg32.dll` já presente no Windows).
  - `Win32_UI_Shell`: abertura de pasta/arquivo de download pelo Explorer (`ShellExecuteW`) já prevista para downloads; impacto mínimo.
- `serde` e `serde_json` passaram a ser declarados diretamente em `aero-core` e `aero-win` (já estavam no workspace e no `Cargo.lock` desde o M0).

## Adicionadas no início do M1 (baixadas do crates.io em 2026-12-23; ainda não usadas pelo binário M1)
| Crate | Versão fixada | Licença | Marco previsto | Para que serve | Impacto aproximado | Alternativa considerada |
|---|---|---|---|---|---|---|
| `adblock` | `0.14.0` | `MPL-2.0` | M2 (em uso desde o M2) | Bloqueio de anúncios/rastreadores (Brave adblock-rust), motor em memória | Médio (compilado no release; listas offline pequenas) | Filtro próprio por regex (mais fraco e lento); listas externas online (quebraria offline/privacidade) |
| `rusqlite` | `0.44.0` (`bundled`) | `MIT` | M3 | SQLite local versionado para histórico/favoritos/leituras/downloads/permissões e consistência entre janelas | Médio (+~1 MB no binário com SQLite embutido) | `dados.json` (sem consultas/migrações e com corrida entre janelas) |
| `sha2` | `0.11.3` | `MIT OR Apache-2.0` | M5 | SHA-256 de pacote de atualização | Baixo | Implementação manual (arriscada) |
| `ed25519-dalek` | `3.0.0` | `BSD-3-Clause` | M5 | Assinatura Ed25519 opcional de atualizações | Baixo-médio (cripto pura em Rust) | Só hash SHA-256 (sem autoria) |

## Atualização do M3 (concluído, 2026-12-24)
- `rusqlite 0.44.0` (`bundled`, MIT) passou a ser **usado de fato** pelo `aero-core` (`storage.rs`: esquema SQLite versionado com `PRAGMA user_version = 1`, migração única de `dados.json`, transações e cofre de blobs opacos). Impacto no binário: o executável passou de `4.433.408` (M2) para `5.824.512 bytes` (+1.391.104 bytes, somando SQLite embutido, código novo e recursos da casca); o crate `rusqlite` já estava baixado/registrado desde o M1.
- `windows 0.62` ganhou features mínimas em `crates/aero-win/Cargo.toml` (impacto apenas de link dinâmico com DLLs do Windows, sem downloads novos de crates):
  - `Win32_Security_Cryptography`: `CryptProtectData`/`CryptUnprotectData` (DPAPI do usuário) para o cofre de senhas (`crypt32.dll`).
  - `Security_Credentials_UI`: `UserConsentVerifier` (Windows Hello/PIN) para confirmar antes de revelar/copiar senha (WinRT, sem download extra).
  - `Win32_Security_Credentials`: `CredUIPromptForWindowsCredentialsW`/`LogonUserW` como alternativa quando não há Windows Hello configurado (`credui.dll`/`advapi32.dll`).
  - `Win32_System_DataExchange` e `Win32_System_Memory`: área de transferência do Windows para o botão Copiar senha e buffers do cofre (`user32.dll`/`kernel32.dll`).
  - `Win32_UI_Controls_Dialogs` (já habilitada na D1) também é usada no seletor de pasta de downloads (`IFileOpenDialog`/`SHGetKnownFolderPath`) e no seletor de arquivo de importação (`GetOpenFileNameW`); `Win32_UI_Shell` segue para abrir arquivo/pasta de downloads.
- `windows-future 0.3.2` (`MIT OR Apache-2.0`) declarado diretamente em `aero-win` (já estava no `Cargo.lock` como dependência transitiva de `windows 0.62`, sem novo download): fornece `Async::join()` para aguardar a confirmação assíncrona do Windows Hello sem runtime async adicional. Alternativa considerada: criar executor `block_on` próprio (mais código e risco de deadlock); `pollster` (nova crate desnecessária).
- `sha2` e `ed25519-dalek` seguem reservados para o M5 (ainda não usados pelo binário; aviso de dependência não usada é esperado).

Ainda **não adicionadas** (previstas para M3, não foram necessárias): `time = "0.3.55"` (`MIT OR Apache-2.0`), `base64 = "0.23.1"` (`MIT OR Apache-2.0`), `rfd = "0.18.0"` (`MIT`). Timestamps usam `std::time` e o cofre usa blob binário; seletores usam diálogos nativos do `windows`.

## Atualização do M4 (concluído, 2026-12-24)
- **Nenhuma crate nova** e nenhuma feature nova do `windows 0.62`. `ShellExecuteW` (abrir protocolo externo após confirmação) já vem em `Win32_UI_Shell`; os eventos `ServerCertificateErrorDetected`, `PermissionRequested` e `LaunchingExternalUriScheme` já vêm em `webview2-com 0.39.1`.
- Executável: `5.824.512` (M3) → `5.930.496 bytes` (+105.984 bytes, só código próprio).

## Atualização do M5 (concluído, 2026-12-24)
- **Nenhuma crate nova baixada.** `sha2 0.11.3` e `ed25519-dalek 3.0.0`, registradas desde o M1, passaram a ser **usadas de fato** em `aero-core/src/update.rs`:
| Crate | Versão | Licença | Função no Aero | Impacto medido | Alternativa considerada |
|---|---|---|---|---|---|
| `sha2` | `0.11.3` | `MIT OR Apache-2.0` | SHA-256 do executável de atualização, comparado com o `.sha256` ao lado | Executável M4 `5.930.496` → M5 `6.046.720 bytes` (+116.224 bytes, somando as duas crates e o código novo) | Implementação manual (arriscada); `CryptoAPI`/`BCrypt` do Windows (prenderia a regra no Win32, proibido no `aero-core`) |
| `ed25519-dalek` | `3.0.0` (padrão: `fast`, `zeroize`) | `BSD-3-Clause` | Verificação Ed25519 (`verify_strict`) da assinatura `.sig`, exigida assim que houver chave pública embutida | (incluído acima) | Só SHA-256 (detecta corrupção, não prova autoria); Authenticode (depende de certificado pago, decisão de João) |
- O instalador usa **Inno Setup 7** (ferramenta de build já instalada desde o M0, não é dependência do binário).
