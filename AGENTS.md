# Regras Permanentes do Projeto Aero

Este arquivo define as regras imutáveis para qualquer agente trabalhando no repositório **Aero**.

## Identidade e Idioma
- **Produto:** Aero, navegador de uso diário mais leve que o Brave.
- **Plataforma atual:** Windows 10/11 64 bits primeiro. Linux/LaxOS é porte futuro (não construir agora).
- **Idioma:** interface, mensagens, erros, instalador, commits resumidos, `STATE.md` e relatórios em **português do Brasil (pt-BR)**.
- **Usuário (João):** apenas testa o resultado e relata bugs com print. Nunca peça para João compilar, instalar ferramenta de build, editar código ou rodar comando de desenvolvedor.

## Arquitetura Obrigatória
- **Casca 100% própria em Rust** com workspace separado:
  - `crates/aero-core`: núcleo multiplataforma (abas, janelas, regras de suspensão, histórico, favoritos, bloqueio, configurações, migrações de perfil, restauração de sessão, validação de URL/protocolo). **Proibido** misturar Win32/COM neste crate.
  - `crates/aero-platform`: traits de plataforma e motor de renderização (preparando futuro porte WebKitGTK/Linux e experimento Servo atrás de feature flag opcional).
  - `crates/aero-win`: camada Windows (janela `tao`, WebView2 do sistema via `wry` + `webview2-com` + `windows`, DPAPI, shell nativo leve).
  - `crates/aero`: binário executável principal.
- **Motor:** WebView2 Runtime do sistema no Windows.
- **Proibido:** Electron, Chromium embutido (CEF), Tauri como produto disfarçado, serviços em segundo plano quando o navegador está fechado, telemetria, conta, sincronização, cripto, IA embutida, compras ou feed de notícias na nova aba.
- **Servo:** apenas experimento futuro atrás de feature flag, nunca padrão.

## Orçamento de Leveza e Benchmark
- Abertura utilizável: meta `< 1 s` (frio e quente medidos separadamente).
- Parado com 1 aba leve: meta `< 150 MB` somando **todos** os processos do Aero (incluindo processos WebView2 filhos). Se estourar, reportar honestamente por processo.
- CPU parado: próximo de zero. Fechou, acabou (nenhum processo órfão).
- Benchmarks sempre honestos: mesmo PC, mesma rede, perfis limpos, 3+ repetições, reportando mediana e números crus, **incluindo onde o Aero perder**.

## Segurança e Privacidade
- HTTPS preferencial; aviso bloqueante para certificado inválido, nunca ignorar silenciosamente e nunca preencher senha em página com erro de certificado.
- Permissões por site negadas/perguntando por padrão.
- Senhas nunca em texto puro nem SQLite aberto (sempre DPAPI / cofre do Windows).
- Protocolos externos sempre pedem confirmação antes de abrir.
- Atualizações sempre verificadas por hash/assinatura antes de instalar.
- Sem telemetria; log de erro apenas local e desligável.

## Regras de Processo e Honestidade
- Ordem obrigatória dos marcos: `M0 → M1 → M2 → M3 → M4 → M5`.
- Cada marco termina com: testes rodados, `STATE.md` atualizado, executável em `entregas/M<N>/`, relatório em `docs/relatorio-M<N>.md` e commit no git local.
- **Nunca** finja que instalou skill, executou teste ou mediu benchmark.
- **Nunca** invente número, versão de crate ou servidor de atualização. O único servidor de atualização é o GitHub Releases do repositório oficial (decisão de João, 2026-12-24).
- Antes de adicionar qualquer crate: registrar função, versão, licença, impacto aproximado e alternativa considerada em `docs/dependencias.md` / `STATE.md`.
- Toda limitação técnica ou divergência deve ser provada e registrada em `STATE.md` antes de qualquer alternativa.

## Código aberto, distribuição e atualização (desde 2026-12-24)
- **Repositório oficial:** https://github.com/DizzySFz/Aero-Browser (público). Não criar outro, não renomear, não mudar visibilidade sem ordem de João.
- **Licença:** código próprio MIT (`LICENSE`); terceiros em `THIRD_PARTY_NOTICES.md`, regenerado por `scripts/gerar-avisos-terceiros.py` quando o `Cargo.lock` mudar. Projeto sem fins lucrativos: nada de conta paga, assinatura, anúncio, cripto, recompensa ou telemetria.
- **Distribuição:** executáveis só em GitHub Releases, nunca commitados. Cada release tem exatamente `Aero-Setup-x64.exe`, `Aero-Portable-x64.zip` e `SHA256SUMS.txt`, gerados por `scripts/empacotar.ps1` (o mesmo script no PC e no `.github/workflows/release.yml`).
- **Versão:** uma só, em `[workspace.package]` do `Cargo.toml` (`scripts/definir-versao.ps1`); exe, instalador, tela de Configurações e tag `vX.Y.Z` têm de bater. Cada versão precisa de `docs/novidades/vX.Y.Z.md`.
- **Atualização:** consulta a API pública do GitHub (`releases/latest`) sem token nem identificador; baixa só com clique do usuário; executa o instalador só se o SHA-256 conferir com o `SHA256SUMS.txt` da mesma release; nunca atualiza em silêncio; nada roda com o Aero fechado.
- **Assinatura:** sem certificado pago. Nunca inventar assinatura; documentar o aviso do SmartScreen e a conferência do SHA-256.
- **Segredos:** nunca colocar token, senha ou chave no código, no workflow ou no executável; o workflow usa só o token automático do Actions com `contents: write` no job de release. Nunca pedir senha/token/2FA a João.
- **Publicação:** commits públicos com o e-mail anônimo do GitHub (`DizzySFz@users.noreply.github.com`); varrer segredos e caminhos pessoais antes de cada push.
