---
name: testes-instalacao-atualizacao
description: Roteiro de testes de instalação limpa, portátil, atualização ponta a ponta e desinstalação do Aero. Use antes de dizer "pronto para baixar".
---
# Testes de instalação e atualização (skill local do Aero)
**Origem:** local, criada em 2026-12-24.

1. Instalação silenciosa por usuário em pasta de teste: código 0, versão certa, atalho, desinstalador em HKCU, registro de navegador, 0 serviços, 0 tarefas.
2. Abrir sites públicos sem login (Google, YouTube, GitHub, WhatsApp Web inicial) com perfil de teste; fechar; 0 processos.
3. Portátil: extrair em pasta nova, abrir, confirmar `Perfil\` ao lado, fechar, apagar a pasta.
4. Atualização: instalar versão anterior de teste, consultar a release oficial, baixar, conferir hash, instalar com `/ABRIRAERO`, provar favoritos/histórico/sessão preservados.
5. Desinstalar mantendo e apagando dados. **Nunca apagar os dados reais de João**: renomear `%LOCALAPPDATA%\ProjetoAero` para backup antes e restaurar depois.
6. Registrar tudo em JSON em `docs/` e no `STATE.md`, inclusive o que não deu para testar.
