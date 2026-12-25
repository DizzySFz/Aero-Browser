# Aero {{VERSAO}}

Navegador leve para Windows com casca própria em Rust e o motor WebView2 do sistema. Visual inspirado no Safari/macOS Sequoia. Código aberto (MIT), sem conta, sem telemetria e com bloqueio de rastreadores ligado de fábrica.

## Novidades

{{NOVIDADES}}

## Como baixar

| Arquivo | Para quem | Tamanho |
|---|---|---|
| **Aero-Setup-x64.exe** | Instalação normal (recomendado). Instala só para o seu usuário, sem pedir administrador. | {{TAM_SETUP}} |
| **Aero-Portable-x64.zip** | Versão portátil: extraia e abra o `aero.exe`. Dados ficam na pasta `Perfil` ao lado. | {{TAM_ZIP}} |
| **SHA256SUMS.txt** | Hashes SHA-256 para conferir os downloads. | — |

Baixe **somente** desta página oficial: https://github.com/DizzySFz/Aero-Browser/releases

## Requisitos

- Windows 10 (1809 ou mais novo) ou Windows 11, 64 bits.
- Microsoft Edge WebView2 Runtime. Já vem no Windows 11; se faltar, o instalador oferece baixar o oficial da Microsoft.

## Aviso do Windows (SmartScreen)

O Aero é um projeto aberto sem fins lucrativos e **não tem certificado de assinatura de código pago**. Por isso o Windows pode mostrar "O Windows protegeu o computador" ou "Editor desconhecido". Para seguir: **Mais informações → Executar assim mesmo**, depois de conferir o SHA-256 abaixo.

Como conferir no PowerShell (na pasta do download):

```powershell
Get-FileHash .\Aero-Setup-x64.exe -Algorithm SHA256
```

O resultado tem de ser igual à linha do arquivo abaixo (maiúsculas e minúsculas não importam):

```text
{{SHA256SUMS}}
```

## Atualização

Em **Configurações › Avançado › Verificar atualizações**, o Aero consulta esta página de releases, mostra a versão nova e só baixa com o seu clique. O instalador só roda se o SHA-256 conferir com o `SHA256SUMS.txt` da mesma release. Favoritos, histórico, senhas e abas são mantidos.

## Limitações conhecidas

- Extensões do Chrome não são suportadas.
- Conteúdo com DRM depende do que o WebView2 do Windows suporta.
- Sem sincronização com celular ou outros computadores (não há conta, de propósito).
- Abertura ainda é mais lenta que a do Brave nos testes do projeto; memória privada e CPU parado são menores.
