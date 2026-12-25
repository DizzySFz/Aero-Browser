---
name: testes-benchmark-brave
description: Executa bateria de testes automatizados (cargo test), testes reais em sites públicos sem login e benchmark justo contra o Brave seguindo o método da seção 2 do prompt. Use ao fechar marcos e no relatório final M5.
---

# Testes Automatizados e Benchmark vs Brave (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Rodar `cargo test --workspace` em todo marco e colar resultado resumido real no relatório.
2. Benchmark justo Aero vs Brave:
   - Mesmo PC, mesma rede, mesmo horário aproximado, perfis limpos nos dois, bloqueio padrão ligado.
   - Cenários: abertura a frio, abertura a quente, 1 aba leve, 5 abas comuns, 10 abas comuns, 10 abas após 5 min sem tocar nas inativas, 1 aba pesada ativa pública.
   - Métricas: tempo até utilizável, Working Set total, Private Bytes total, CPU média 60s parado, pico ao trocar de aba.
   - 3+ repetições por cenário, reportando valores crus e mediana.
   - Listar URLs exatas usadas e registrar onde o Aero perdeu, quanto e por quê.
3. Sites reais sem login/conta: Google, YouTube, Gmail (página pública), GitHub, WhatsApp Web (tela inicial), notícia pesada com anúncio, banco (página pública inicial). Registrar resultado honesto e limitações.
