---
name: acessibilidade-ui-windows
description: Garante navegação por teclado, foco visível, nomes acessíveis para leitores de tela Windows, escala DPI 100%-200%, fonte ajustável e respeito à redução de movimento. Use ao criar ou revisar controles da casca e páginas internas.
---

# Acessibilidade de Interface Windows (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Controles nativos da barra (`EDIT` de endereços, botões, abas) devem ter texto/nome acessível claro em pt-BR e ordem de foco `Tab` lógica.
2. Declarar awareness Per-Monitor DPI V2 no manifesto Windows e recalcular alturas/fontes/margens via `GetDpiForWindow` em `WM_DPICHANGED` (testar escalas 100%, 125%, 150%, 200%).
3. Páginas internas (`aero://`): HTML semântico, `lang="pt-BR"`, `aria-label` nos controles, foco `:focus-visible` nítido, contraste mínimo WCAG AA (4.5:1) nos temas claro e escuro.
4. Respeitar `prefers-reduced-motion: reduce` e preferência de redução de movimento do Windows.
5. Permitir ajuste de escala de fonte da interface sem cortar rótulos ou sobrepor elementos.
