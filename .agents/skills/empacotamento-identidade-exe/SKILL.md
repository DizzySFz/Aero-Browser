---
name: empacotamento-identidade-exe
description: Configura recursos de versão, manifesto Per-Monitor DPI V2, ícone multi-tamanho (.ico), perfil de compilação release otimizado para tamanho/velocidade e geração do pacote portátil e entregas por marco. Use em builds de entrega e M5.
---

# Empacotamento e Identidade do Executável (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Incluir `build.rs` no binário `aero` para embutir ícone `.ico` próprio, manifesto (Windows 10/11 compat, Per-Monitor V2 DPI, Common Controls v6) e `VERSIONINFO` (ProductName="Aero", CompanyName="Projeto Aero", FileDescription="Navegador Aero", FileVersion).
2. Perfil `[profile.release]`: `opt-level = "s"` ou `3` (avaliar equilíbrio tamanho/velocidade), `lto = "thin"`, `strip = true`, `panic = "unwind"` (permitir captura controlada em vez de abortar bruscamente se um módulo falhar).
3. Usar `windows_subsystem = "windows"` em builds normais (sem abrir janela de console preta), permitindo modo diagnóstico quando necessário via arquivo de log ou stdout redirecionado.
4. Guardar cada executável de marco em `entregas/M<N>/aero-M<N>-v<versao>.exe` (com SHA-256 registrado).
5. Assinatura digital Authenticode fica documentada comoTODO até João fornecer certificado; nunca usar certificado autoassinado enganoso em entrega final sem avisar.
