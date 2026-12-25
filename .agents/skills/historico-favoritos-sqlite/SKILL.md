---
name: historico-favoritos-sqlite
description: Implementa armazenamento SQLite versionado com rusqlite para histórico local pesquisável, favoritos com pastas, importação HTML/Chromium e sugestões locais da barra de endereços. Use no M3.
---

# Histórico e Favoritos em SQLite (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Banco em `%LOCALAPPDATA%\Aero\perfil\aero.db` (ou caminho de perfil configurado) usando `rusqlite` com SQLite embutido (`bundled`).
2. Migrações versionadas em tabela `schema_migrations` dentro de transações atômicas; nunca apagar dados em atualização de esquema.
3. Histórico: `url`, `titulo`, `visitado_em`, `contagem`. Pesquisar localmente sem rede; permitir apagar por item, por período (última hora, hoje, últimos 7 dias, tudo).
4. Favoritos: árvore com pastas, ordem, título e URL. Suportar importação de arquivo HTML padrão Netscape e leitura opcional de `Bookmarks` de Brave/Chrome/Edge somente mediante ação explícita do usuário; nunca sobrescrever favoritos existentes sem perguntar.
5. Sugestões da barra de endereços consultam apenas histórico e favoritos locais.
6. Incluir rotina de backup/exportação e restauração testada do perfil completo.
