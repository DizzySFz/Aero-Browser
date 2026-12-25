---
name: privacidade-seguranca-navegador
description: Define regras de HTTPS, validação/bloqueio de certificados inválidos, permissões por site negadas por padrão, protocolos externos com confirmação e ausência total de telemetria. Use no M4 e em revisões de segurança.
---

# Privacidade e Segurança de Navegador (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Nunca ignorar erro de certificado silenciosamente. Interceptar `ServerCertificateErrorDetected` (`ICoreWebView2_14`): exibir página/diálogo bloqueante em pt-BR com detalhes (motivo, host, emissor, validade) e saída segura. Nunca preencher senha em página com erro de certificado.
2. Permissões (`PermissionRequested`): câmera, microfone, localização, notificações, área de transferência, reprodução automática — perguntar/negar por padrão. Oferecer: "Permitir uma vez", "Sempre permitir neste site" e "Bloquear". Decisões revogáveis nas configurações.
3. Protocolos externos (`mailto:`, `tel:`, apps Windows): interceptar navegação e pedir confirmação explícita antes de chamar `ShellExecuteW`.
4. Isolamento: janela privada usa perfil temporário separado, sem histórico, cookies/cache persistentes ou senhas salvas.
5. Zero telemetria: não enviar URLs, buscas, contadores ou erros para servidores externos. Auditar conexões de rede do processo `aero.exe` no M4.
6. Rodar auditoria de dependências (`cargo audit` quando disponível ou verificação manual de advisories) antes de cada release.
