---
name: github-releases-atualizacao
description: Atualização do Aero pelo GitHub Releases (API pública, SHA256SUMS, consentimento). Use ao mexer em update.rs/update_github.rs ou nas releases.
---
# Atualização pelo GitHub Releases (skill local do Aero)
**Origem:** local, criada em 2026-12-24.

1. Fonte única: `https://api.github.com/repos/DizzySFz/Aero-Browser/releases/latest`, sem token, sem identificador; `User-Agent: Aero/<versão>`.
2. Recusar rascunho, pré-lançamento, `html_url` fora do repositório oficial e arquivos cujo `browser_download_url` não comece com `https://github.com/DizzySFz/Aero-Browser/releases/download/<tag>/`.
3. Comparar versão semântica; se não houver versão nova, dizer "já está na versão mais recente".
4. Baixar só com clique; conferir tamanho, `MZ` e SHA-256 contra o `SHA256SUMS.txt` da mesma release; reler do disco e reconferir antes de executar; apagar se falhar.
5. Instalar com o Inno (`/SILENT /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS /ABRIRAERO`); o perfil fica em `%LOCALAPPDATA%\ProjetoAero` e não é tocado. Releases antigas nunca são apagadas (servem para voltar de versão).
6. Portátil: não roda instalador; abre a página da release.
