---
name: atualizacao-segura-perfil
description: Implementa verificação e aplicação de atualização por pacote local (com hash SHA-256 e assinatura Ed25519 opcional) preservando perfil, abas e senhas, com rollback simples. Fonte online: GitHub Releases (skill github-releases-atualizacao). Use no M5.
---

# Atualização Segura sem Quebrar Perfil (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Desde 2026-12-24 a fonte online oficial é o GitHub Releases do repositório (ver skill `github-releases-atualizacao`); este procedimento cobre a atualização a partir de arquivo local.
2. Suportar instalação a partir de pacote local (`.zip`/`.exe` + manifesto JSON) verificado por SHA-256 obrigatório e assinatura Ed25519 (`ed25519-dalek`) quando chave pública estiver configurada.
3. Falha na verificação cancela imediatamente a instalação e exibe aviso claro em pt-BR.
4. Nunca tocar em `%LOCALAPPDATA%\Aero\perfil` durante atualização; guardar backup da versão anterior do executável para permitir rollback caso a nova versão falhe ao iniciar.
5. Zero serviço residente: nenhuma verificação quando o Aero estiver fechado.
6. Registrar em `STATE.md` o que falta João definir/fornecer (URL de hospedagem e chave/certificado de assinatura).
