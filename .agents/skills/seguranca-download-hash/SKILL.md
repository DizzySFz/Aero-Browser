---
name: seguranca-download-hash
description: Regras de segurança de download e verificação SHA-256 do Aero. Use ao mexer em qualquer código que baixe ou execute arquivo.
---
# Segurança de download e hash (skill local do Aero)
**Origem:** local, criada em 2026-12-24.

1. Só HTTPS; redirecionamento HTTPS→HTTP proibido (WinHTTP `REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP`); TLS 1.2/1.3.
2. Limite de tamanho em toda leitura de rede; tamanho final tem de bater com o anunciado.
3. Hash calculado sobre os bytes baixados **e** sobre o arquivo relido do disco antes de executar.
4. Erro de rede/hash = apagar download, não executar nada, mensagem em pt-BR.
5. Limite honesto: SHA256SUMS da mesma release protege contra download corrompido/trocado no caminho, não contra conta do GitHub comprometida. Assinatura (Ed25519/Authenticode) é decisão de João.
