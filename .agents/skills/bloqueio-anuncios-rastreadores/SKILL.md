---
name: bloqueio-anuncios-rastreadores
description: Integra o motor adblock (adblock-rust) para bloqueio de rede e cosmético com listas embutidas offline e atualização segura sem quebrar navegação. Use no M2 e em correções de filtros ou compatibilidade de sites.
---

# Bloqueio de Anúncios e Rastreadores (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Usar crate `adblock` (Brave adblock-rust, MPL-2.0) diretamente em `aero-core`.
2. Embutir listas enxutas (EasyList, EasyPrivacy e lista pt-BR com licença verificada) para funcionar offline no primeiro uso.
3. No `WebResourceRequested` do WebView2, consultar o motor `adblock` usando URL, `source_url` e `resource_type`; se bloqueado, responder com status vazio/403 apropriado ou cancelar e incrementar contador da aba + total.
4. Aplicar filtros cosméticos via script injetado apenas quando a página terminar o DOM e o bloqueio não estiver desativado para o domínio.
5. Desativar por domínio com 1 clique; persistir exceções em SQLite/JSON local.
6. Atualização de lista em arquivo temporário → parsear e validar → só então substituir atomicamente a lista ativa; se falhar/corromper, manter a anterior e avisar o usuário.
7. Sem "anúncios aceitáveis" pagos e sem telemetria de bloqueio.
