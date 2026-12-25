# Segurança

## Como relatar uma vulnerabilidade

Use o relato privado do GitHub: aba **Security** do repositório
https://github.com/DizzySFz/Aero-Browser → **Report a vulnerability**.
Não abra issue pública para falha de segurança.

Inclua, se puder: versão do Aero (Configurações › Avançado), versão do Windows,
passos para reproduzir e o que você esperava acontecer.

## O que é considerado

- Atualização que instala arquivo sem conferir o SHA-256 da release oficial.
- Senha salva legível fora do cofre DPAPI do Windows.
- Página com certificado inválido carregando sem o aviso bloqueante.
- Protocolo externo abrindo sem confirmação.
- Qualquer envio de dados do usuário que não esteja documentado no README.

## Versões com correção

Só a versão mais recente publicada em
https://github.com/DizzySFz/Aero-Browser/releases recebe correções.
