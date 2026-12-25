# Relatório M4 — Segurança e privacidade (2026-12-24)

Entrega: `entregas/M4/aero-M4-v0.1.0.exe` — `5.930.496 bytes` (5,66 MB), SHA-256 `B3887B2F207AC6F2813AD64C991A406BFB9E2B4D652305C4A5C1E33D8AC495BE`.

Continuação do trabalho iniciado pelo OpenCode, que só tinha inspecionado as APIs do WebView2 (`scripts/_inspect.py`); nenhum código do M4 existia antes desta sessão.

## O que foi feito

### 1. Aviso bloqueante de certificado inválido
- `ICoreWebView2_14::add_ServerCertificateErrorDetected` em cada aba: a ação é sempre `CANCEL`, exceto quando o usuário escolheu continuar naquele host nesta execução (`ALWAYS_ALLOW`).
- Painel próprio em pt-BR com causa específica (`aero-core/src/security.rs`, `mensagem_erro_certificado`): nome não confere, vencido, revogado, não confiável, certificado de cliente.
- Botão principal "Voltar para a segurança". "Continuar (inseguro)" fica escondido em "Avançado", vale só até fechar o Aero (nunca é salvo) e **não existe para certificado revogado**.
- Hosts liberados assim nunca recebem preenchimento automático e nunca oferecem salvar senha. O popover de privacidade mostra "Certificado inválido — você escolheu continuar" em vermelho.

### 2. Permissões por site
- `add_PermissionRequested` direto no WebView2 (o manipulador do `wry` foi retirado), com `SetSavesInProfile(false)`: o WebView2 não guarda decisões próprias; a fonte da verdade é a tabela `site_permissions` do `aero.db`.
- Padrão novo (`SitePermission::default_for`): câmera, microfone, localização e notificações **perguntam**; reprodução automática **bloqueada**. Tipos sem coluna própria (área de transferência, sensores, arquivos, downloads múltiplos etc.) sempre perguntam e nunca são lembrados.
- "Perguntar" usa `GetDeferral` + modal na casca ("Permitir"/"Bloquear" + "Lembrar para este site"). Fechar a aba com pedido aberto responde "Bloquear".
- Configurações › Sites lista cada site salvo com seletor Perguntar/Permitir/Bloquear por tipo e botão "Redefinir".
- Janela privada: "Lembrar" vale só para aquela janela (nada é gravado).

### 3. Confirmação real de protocolos externos
- Três caminhos levam à mesma confirmação: navegação da página (`with_navigation_handler`), `LaunchingExternalUriScheme` (`ICoreWebView2_18`, cobre iframes; o diálogo do WebView2 é cancelado) e barra de endereços / `window.open`.
- `classificar_protocolo_externo` proíbe de vez os esquemas usados em ataques no Windows (`ms-msdt`, `search-ms`, `ms-officecmd`, `ms-appinstaller`, `file`, `javascript`, `vbscript`, `hcp`, `ms-word` etc.), letras de unidade, URIs com caracteres de controle ou com mais de 2048 caracteres.
- Só abre via `ShellExecuteW` depois de "Abrir", revalidando no Rust. No máximo 3 pedidos pendentes e sem repetir o mesmo endereço.
- A opção "Confirmar protocolos externos" deixou de ser desligável (AGENTS.md exige confirmação sempre).

### 4. Tema do Windows ao vivo
- `WindowEvent::ThemeChanged` do `tao` + reconferência ao ganhar foco. Com tema "Sistema", o Aero reaplica DWM, casca e abas quando o Windows troca claro/escuro.

### 5. Senhas e formulários do WebView2 desligados
- `with_general_autofill_enabled(false)` + `ICoreWebView2Settings4::SetIsPasswordAutosaveEnabled(false)`: senhas ficam só no cofre DPAPI do Aero.

### 6. Correções de interface ligadas a isso
- O conteúdo web é uma janela filha por cima da casca; modais (inclusive o "Salvar senha" do M3) ficavam escondidos atrás da página. Agora a página é ocultada enquanto há modal, e os modais entram em fila. Esc equivale a "Cancelar/Bloquear".
- Navegação para protocolo externo bloqueada não mostra mais painel de erro falso por trás.

## Testes

- `cargo test --workspace --offline`: **32 passaram, 0 falharam** (`aero-core` 30, `aero-win` 2). Novos: protocolos externos, decisão de permissões, texto de certificado.
- `node --check shell.js`: OK. Build release offline: OK (13 min 37 s neste PC).

### Fumaça com o executável release (`scripts/smoke-m4.ps1` → `docs/smoke-m4-dados.json`)
Captura por `PrintWindow` (a janela do Aero, mesmo atrás de outras). Todos os casos: fechou sozinho com `WM_CLOSE`, **0 processos do Aero restantes**.

| Caso | Resultado observado | Captura |
|---|---|---|
| `expired.badssl.com` | Evento de certificado (status 2) → aviso "Conexão não é segura … vencido" com "Voltar para a segurança" | `m4-cert-expirado.png` |
| `self-signed.badssl.com` | Nesta rodada a rede devolveu `CONNECTION_RESET` (10) sem evento de certificado → página bloqueada com "Conexão interrompida". Numa rodada anterior (build de depuração) veio o evento (status 5). | `m4-cert-autoassinado.png` |
| `wrong.host.badssl.com` | Nesta rodada: reset (10), página bloqueada com erro genérico. Rodadas anteriores: evento status 1 e aviso específico. | `m4-cert-nome-errado.png` |
| `badssl.com` (válido) | Página carregou normalmente | `m4-cert-valido.png` |
| Página local pedindo localização | Modal "Permitir que 127.0.0.1 possa saber sua localização?" com "Lembrar" | `m4-permissao.png` |
| Página local indo para `mailto:` | Modal "Abrir aplicativo externo?" com o endereço; sem erro por trás | `m4-protocolo.png` |
| Página local indo para `ms-msdt:` | Bloqueado sem modal; a página continua | `m4-protocolo-proibido.png` |

### Auditoria (`scripts/auditoria-m4.py` → `docs/auditoria-m4-dados.json`)
- **Telemetria:** 0 crates de rede no `Cargo.lock` (reqwest, hyper, ureq, sentry, opentelemetry etc.); 0 chamadas de rede na casca (`fetch`, `XMLHttpRequest`, `sendBeacon`, `WebSocket`). As 19 URLs "não previstas" são todas dados: regras da lista de bloqueio (`googletagmanager`, `doubleclick`, `google-analytics`), fixtures de teste (`rust-lang.org`, `a.com`) e placeholders `https://...` de campos.
- **Acessibilidade:** 1 botão sem nome acessível encontrado (switches de seções da página inicial) e corrigido → 0. 0 campos sem rótulo, 0 switches sem `aria-checked`. `lang="pt-BR"`, `prefers-reduced-motion`, `:focus-visible`, modal com `aria-labelledby`/`aria-describedby`, painel de erro com `aria-live="assertive"`.

## Onde não está provado / limitações (honesto)
- **Cliques não automatizados:** "Continuar (inseguro)", "Lembrar para este site" + gravação no `aero.db`, "Abrir" de protocolo externo e a tela Configurações › Sites não foram clicados por automação. Precisam de teste manual do João.
- **Tema ao vivo não exercitado:** testar exigiria trocar claro/escuro do Windows do João; não foi feito sem autorização.
- **Rede instável com badssl.com:** em várias rodadas a conexão foi resetada antes do TLS. Nesses casos o WebView2 não emite evento de certificado e o Aero mostra o erro genérico "Conexão interrompida" (a página continua bloqueada; não há caminho para ignorar).
- **Erros de certificado em sub-recursos** (imagem/script de outro host) são cancelados e registrados no log local, sem aviso visual.
- **Sites que já tinham zoom salvo antes do M4** guardaram permissões como "bloquear" (padrão antigo); continuam bloqueados até o usuário mudar em Configurações › Sites.
- **Sem benchmark novo:** durante a sessão a CPU estava em 100% por outros programas (navegador do usuário etc.), então tempos de abertura não são comparáveis. Teste rápido: `aero://nova-aba` pronto em 954/859 ms (M4) vs 2376/1001 ms (M3) no mesmo momento. Benchmark justo fica para o M5.
- **SmartScreen:** o `wry` desliga `msSmartScreenProtection` por padrão (nenhuma URL vai para a Microsoft), o que também tira a checagem de reputação de sites. A telemetria do próprio WebView2 Runtime segue as configurações de diagnóstico do Windows e não é controlada pelo Aero.
- **Acessibilidade:** só análise estática; nenhum teste com Narrador/NVDA.

## Dependências
Nenhuma crate nova e nenhuma feature nova do `windows` (`ShellExecuteW` já vem em `Win32_UI_Shell`).
