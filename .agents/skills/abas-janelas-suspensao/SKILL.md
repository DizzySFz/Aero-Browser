---
name: abas-janelas-suspensao
description: Implementa gestão de múltiplas janelas/abas e suspensão real de abas inativas (IsVisible=false + TrySuspendAsync ou MemoryUsageTargetLevel=Low) com exceções de segurança para não perder estado. Use ao alterar abas, restauração de sessão ou lógica de economia de memória.
---

# Abas, Janelas e Suspensão (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Estados de aba em `aero-core`: `Active`, `Background`, `Suspended`, `Crashed`.
2. Exceções que impedem suspensão automática: áudio/vídeo tocando, download ativo na aba, formulário com texto não salvo, chamada/WebRTC ativa, aba fixada (quando opção estiver desligada) e domínio na lista "nunca suspender".
3. Ordem de suspensão no Windows (WebView2):
   - Caminho principal: `put_IsVisible(false)` no controller e, após ficar oculta, `TrySuspend` (`ICoreWebView2_3`). Se `TrySuspend` retornar `succeeded = true`, marcar `Suspended` (`try_suspend`).
   - Ao reativar: `Resume` (`ICoreWebView2_3`) e `put_IsVisible(true)`.
   - Fallback documentado quando `TrySuspend` falhar ou não se aplicar: `SetMemoryUsageTargetLevel(COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW)` ao inativar e `NORMAL` ao ativar, sem misturar estados contraditórios.
4. Aba dormindo preserva título, favicon, URL e marca visual discreta ("dormindo").
5. Nunca restaurar janelas privadas na restauração de sessão.
6. Registrar contador de abas dormindo e informar honestamente se a memória liberada é estimada ou medida.
