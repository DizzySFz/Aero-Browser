---
name: downloads-navegador
description: Controla downloads via evento DownloadStarting do WebView2, lista persistida localmente, pausa/retomada, pasta configurável, opção perguntar onde salvar e alerta para executáveis. Use no M3.
---

# Downloads do Navegador (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Interceptar `DownloadStarting` (`ICoreWebView2_4`) para registrar metadados no SQLite local, respeitar pasta configurada ou abrir seletor (`rfd`) se "perguntar onde salvar" estiver ativo.
2. Monitorar `BytesReceivedChanged` e `StateChanged` para atualizar progresso em `aero://downloads`.
3. Expor ações: pausar, retomar, cancelar (conforme API `ICoreWebView2DownloadOperation`), abrir arquivo, abrir pasta (selecionando arquivo no Explorer) e limpar lista sem apagar arquivo do disco.
4. Destacar alerta visual claro para extensões executáveis/perigosas (`.exe`, `.msi`, `.bat`, `.cmd`, `.ps1`, `.scr`, `.vbs`).
5. Impedir suspensão automática de aba enquanto houver download em andamento originado nela.
