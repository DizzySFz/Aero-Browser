---
name: empacotamento-portatil
description: Versão portátil do Aero (ZIP com aero-portatil.txt e perfil ao lado). Use ao mexer no empacotamento.
---
# Empacotamento portátil (skill local do Aero)
**Origem:** local, criada em 2026-12-24.

1. ZIP `Aero-Portable-x64.zip` com a pasta `Aero\`: `aero.exe`, `aero-portatil.txt`, `LICENSE.txt`, `THIRD_PARTY_NOTICES.md`.
2. `aero-portatil.txt` ao lado do exe liga o modo portátil: perfil em `Perfil\` ao lado (sem `--user-data-dir`).
3. Nada de registro, atalho, serviço ou tarefa. Testar: extrair em pasta nova, abrir, navegar, fechar, apagar a pasta e confirmar que nada ficou.
4. Senhas continuam no DPAPI do usuário do Windows (não viajam legíveis para outro PC).
