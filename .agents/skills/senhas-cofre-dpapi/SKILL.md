---
name: senhas-cofre-dpapi
description: Armazena credenciais do usuário criptografadas com Windows DPAPI (CryptProtectData/CryptUnprotectData), exigindo confirmação do Windows Hello/usuário para revelar ou copiar e preenchendo apenas no domínio exato. Use no M3.
---

# Senhas e Cofre DPAPI (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Nunca salvar senhas em texto puro em JSON, log ou SQLite aberto.
2. Usar `CryptProtectData` / `CryptUnprotectData` (DPAPI do usuário Windows via crate `windows`) para criptografar cada senha com entropia adicional do perfil do Aero antes de gravar no banco local.
3. Nunca salvar senhas em janela privada nem em domínios marcados como "nunca salvar".
4. Preenchimento automático somente em correspondência **exata** de origem (esquema + host + porta) e somente quando não houver erro de certificado.
5. Tela `aero://senhas`: exigir autenticação do usuário (Windows Hello via `UserConsentVerifier` ou confirmação Win32 `CredUIPromptForWindowsCredentialsW` com fallback honesto se indisponível) antes de revelar ou copiar senha.
6. Exportação de senhas exige aviso forte e confirmação dupla; importação somente de arquivo escolhido pelo usuário.
7. Zerar buffers de senha na memória após uso sempre que prático.
