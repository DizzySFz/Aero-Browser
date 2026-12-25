---
name: webview2-com-ciclo-vida
description: Gerencia criação, navegação, redimensionamento, eventos, suspensão e destruição segura de instâncias CoreWebView2/Controller no Windows via wry e webview2-com. Use ao implementar ou depurar ciclo de vida de abas, ambiente compartilhado, janela privada ou encerramento limpo.
---

# WebView2 COM e Ciclo de Vida (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Usar um único `ICoreWebView2Environment` por perfil normal (compartilha processos Browser/GPU/NetworkService e reduz RAM).
2. Para janela privada, criar pasta de dados temporária única (ou `InPrivate` quando suportado via `ICoreWebView2ControllerOptions::SetIsInPrivateModeEnabled`) e apagar ao fechar a última janela privada.
3. Registrar explicitamente eventos críticos: `NavigationStarting`, `NavigationCompleted`, `DocumentTitleChanged`, `SourceChanged`, `HistoryChanged`, `ProcessFailed`, `NewWindowRequested`, `PermissionRequested`, `DownloadStarting`, `WebResourceRequested`.
4. No encerramento da janela: fechar cada controller (`Close`), soltar referências COM antes de destruir o `HWND`, e verificar que nenhum `msedgewebview2.exe` filho permanece vivo.
5. Nunca usar `unwrap()` em callbacks COM que podem disparar após o fechamento da aba ou janela.
6. Tratar `ProcessFailed` exibindo página de erro em pt-BR com botão "Recarregar aba", nunca tela branca muda.
