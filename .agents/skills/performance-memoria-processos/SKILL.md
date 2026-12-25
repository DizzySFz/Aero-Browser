---
name: performance-memoria-processos
description: Mede tempo de abertura (frio e quente), RAM total somando todos os processos filhos (Working Set e Private Bytes), CPU parada em 60s e pico ao trocar aba. Use em M0, M2 e M5 para comprovar leveza sem esconder processos.
---

# Performance e Memória por Processo (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Enumerar árvore completa de processos (`aero.exe` + todos os `msedgewebview2.exe` com `ParentProcessId` descendente de `aero.exe`; mesmo critério para `brave.exe`).
2. Coletar tanto **Working Set** (`WorkingSetSize`) quanto **Private Bytes** (`PrivateUsage` / `PM`) somando todos os processos da árvore, e registrar também o detalhamento por tipo/processo quando exceder o orçamento de 150 MB.
3. Medir abertura a frio (primeira execução após limpar cache de sessão) e a quente (execuções seguintes) separadamente, até a janela estar visível e respondendo (barra desenhada + página inicial carregada).
4. Medir CPU média em 60 segundos parado usando delta de tempo de CPU de todos os processos da árvore / (60s * núcleos lógicos).
5. Sempre executar **3+ repetições** e reportar todos os valores crus + **mediana**.
6. Ao encerrar, aguardar 3 segundos e confirmar `0` processos restantes.
