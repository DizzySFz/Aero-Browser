---
name: design-ui-temas
description: Define a identidade visual própria do Aero (cores, tipografia, ícones vetoriais, tema claro/escuro seguindo o Windows ou fixo) sem copiar marca do Brave/Chrome/Edge. Use ao estilizar casca nativa e páginas aero://.
---

# Design de Interface Própria e Temas (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Linguagem visual própria: limpa, rápida, silenciosa, sem banners, sem notícias, sem cripto, sem IA embutida.
2. Tema claro e escuro sincronizáveis com o registro do Windows (`AppsUseLightTheme`) ou fixos à escolha, aplicados instantaneamente sem reiniciar.
3. Aplicar barra de título escura/clara via `DwmSetWindowAttribute` (`DWMWA_USE_IMMUTABLE_DARK_MODE`).
4. Ícone próprio do Aero gerado no projeto (`.ico` com tamanhos 16, 24, 32, 48, 64, 256 px), distinto de Brave/Chrome/Edge.
5. Garantir contraste legível (WCAG AA) e estados claros de hover, ativo, foco, aba dormindo e janela privada (tom violeta/índigo discreto ou selo "Privada").
