---
name: licencas-open-source
description: Licença MIT do Aero e avisos de terceiros. Use quando o Cargo.lock mudar ou antes de publicar release.
---
# Licenças e avisos de terceiros (skill local do Aero)
**Origem:** local, criada em 2026-12-24.

1. Código próprio: MIT (`LICENSE`), copyright "João Victor (CamposDev) e colaboradores do Projeto Aero".
2. Rodar `python -I scripts/gerar-avisos-terceiros.py` sempre que o `Cargo.lock` mudar: lista todos os crates do alvo Windows x64 com licença SPDX e copia os textos de licença que vêm nos pacotes.
3. Destaques obrigatórios: adblock-rust (MPL-2.0, Brave Software, sem modificações), SQLite (domínio público), bibliotecas do WebView2 SDK (Microsoft), Inno Setup (só ferramenta de build).
4. A lista de filtros embutida é própria; se um dia incorporar EasyList ou outra lista, registrar a licença dela (GPL-3.0/CC BY-SA) antes.
5. `LICENSE` e `THIRD_PARTY_NOTICES.md` vão dentro do instalador e do ZIP.
