---
name: github-actions-build-windows
description: Build, testes e pacotes do Aero no GitHub Actions (windows-latest). Use ao mexer em .github/workflows.
---
# Build Windows no GitHub Actions (skill local do Aero)
**Origem:** local, criada em 2026-12-24. Revisada com a skill `ultrapowers-dev:ci-cd` (Datatide, MIT) da sessão do Claude Code.

1. Dois workflows: `ci.yml` (testes em todo push/PR) e `release.yml` (tag `vX.Y.Z` → release).
2. Actions de terceiros fixadas por **SHA de commit** com a versão em comentário; conferir a versão atual pela API pública do GitHub antes de trocar.
3. `permissions: contents: read` no topo; `contents: write` só no job que publica. Só o `github.token`; nenhum segredo extra. `persist-credentials: false`.
4. Rust fixo (`rustup toolchain install 1.100.1`), `cargo ... --locked`, cache só de registry/git/target.
5. O empacotamento roda **o mesmo** `scripts/empacotar.ps1` usado no PC; o workflow só confere e publica.
6. Release sem um dos 3 arquivos = falha do job, nunca publicação parcial.
