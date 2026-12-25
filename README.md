# Aero

**Navegador leve para Windows, com visual inspirado no Safari/macOS Sequoia, sem conta, sem telemetria e com bloqueio de rastreadores ligado de fábrica.**

O Aero tem casca própria escrita em Rust e usa o motor **WebView2 que já vem no Windows**. Não embute Chromium nem usa Electron, e não tem IA embutida, sistema de pontos, cripto ou feed de notícias. Código aberto sob licença MIT.

![Página inicial do Aero no tema claro](docs/prints/inicio-claro.png)

## Baixar

Página oficial de downloads: **https://github.com/DizzySFz/Aero-Browser/releases/latest**

| Arquivo | Para quem |
|---|---|
| `Aero-Setup-x64.exe` | Instalação normal (recomendado). Instala só para o seu usuário, sem pedir administrador, com atalho no Menu Iniciar. |
| `Aero-Portable-x64.zip` | Portátil: extraia e abra `aero.exe`. Nada é instalado; os dados ficam na pasta `Perfil` ao lado. |
| `SHA256SUMS.txt` | Hashes SHA-256 para conferir os dois arquivos acima. |

**Requisitos:** Windows 10 (1809+) ou Windows 11, 64 bits, com o Microsoft Edge WebView2 Runtime (já vem no Windows 11; se faltar, o instalador oferece baixar o oficial da Microsoft).

### Aviso do Windows (SmartScreen)

O Aero é um projeto aberto sem fins lucrativos e **não tem certificado de assinatura de código pago**. Por isso o Windows pode avisar "O Windows protegeu o computador" ou "Editor desconhecido". Isso não significa vírus, mas também não é prova de que o arquivo é o oficial. Antes de clicar em **Mais informações → Executar assim mesmo**:

1. Baixe somente da página de Releases acima.
2. Confira o SHA-256 no PowerShell, na pasta do download:
   ```powershell
   Get-FileHash .\Aero-Setup-x64.exe -Algorithm SHA256
   ```
3. Compare com a linha do arquivo em `SHA256SUMS.txt` da mesma release.

## O que o Aero faz

- **Visual estilo Safari/Sequoia** com arte própria: janela arredondada, botões vermelho/amarelo/verde, barra translúcida, campo de endereço central, abas integradas, barra lateral (Favoritos, Lista de Leitura, Histórico, Grupos de Abas, Relatório de Privacidade, Downloads, Senhas), temas claro e escuro.
- **Bloqueio de anúncios e rastreadores offline** (motor adblock-rust com lista embutida; nada é baixado em segundo plano).
- **Abas inativas dormem** para liberar memória; abas com áudio, download ou fixadas ficam acordadas.
- **Senhas no cofre DPAPI do Windows**, nunca em texto puro, com confirmação do Windows Hello/PIN para revelar.
- **Aviso bloqueante de certificado inválido**, permissões por site (perguntar por padrão) e confirmação antes de abrir protocolos externos (`mailto:`, `tel:` etc.).
- **Importação de favoritos** (HTML/JSON), downloads próprios e zoom por site.
- **Atualização pelo GitHub**: em Configurações › Avançado › *Verificar atualizações*.

## Privacidade

- Sem conta, sem sincronização, sem telemetria, sem anúncios.
- Log de erro só local e desligado por padrão.
- O Aero só faz uma conexão própria: a **verificação de atualização**, uma requisição HTTPS comum para `api.github.com` pedindo a release mais recente deste repositório. Ela leva o cabeçalho `User-Agent: Aero/<versão>`, exigido pela API do GitHub, e nenhum token, identificador ou histórico. Como em qualquer conexão, o GitHub vê o seu endereço IP. Acontece quando você clica em *Verificar atualizações* e, se a opção *Verificar ao abrir* estiver ligada (padrão), uma vez alguns segundos depois de abrir. Dá para desligar em Configurações › Avançado.
- O download da atualização só acontece com o seu clique, e o instalador só roda se o SHA-256 conferir com o `SHA256SUMS.txt` da mesma release.
- Fechou o Aero, acabou: nenhum serviço, tarefa agendada ou processo fica rodando.

## Limitações honestas

- **Extensões do Chrome não são suportadas.**
- **DRM** (alguns serviços de vídeo) depende do que o WebView2 do Windows suporta.
- **Sem sincronização** com celular ou outros PCs (não há conta, de propósito).
- **Só Windows** por enquanto. Linux é um porte futuro.
- Nos testes do projeto, **a abertura é mais lenta que a do Brave**. Memória privada e CPU parado são menores, e as abas suspensas economizam bastante. Os números crus estão em `docs/relatorio-M5.md`.
- Sem assinatura de código paga: veja o aviso do SmartScreen acima.

## Compilar a partir do código

Para quem quiser compilar (usuários comuns só precisam do instalador):

1. Windows 10/11 x64 com **Rust 1.100.1** (`rustup`), **Visual Studio Build Tools 2022** (C++ e Windows SDK) e **Inno Setup 6.3+ ou 7** (só para gerar o instalador).
2. Clone o repositório:
   ```powershell
   git clone https://github.com/DizzySFz/Aero-Browser.git
   ```
3. Rode o navegador em modo de desenvolvimento:
   ```powershell
   cargo run -p aero
   ```
4. Gere instalador, portátil e `SHA256SUMS.txt` em `dist\` (o mesmo script do GitHub Actions):
   ```powershell
   .\scripts\empacotar.ps1
   ```

Estrutura do código:
- `crates/aero-core`: regras multiplataforma (abas, histórico, favoritos, bloqueio, configurações, atualização).
- `crates/aero-platform`: interfaces de plataforma.
- `crates/aero-win`: janela, WebView2, cofre DPAPI e rede da atualização (WinHTTP).
- `crates/aero`: o executável.

Para publicar uma versão: defina a versão com `scripts\definir-versao.ps1`, escreva `docs\novidades\vX.Y.Z.md`, faça o commit e envie a tag `vX.Y.Z`. O workflow `.github/workflows/release.yml` testa, empacota e publica a release.

## Licença

Código próprio do Aero: **MIT** (veja [`LICENSE`](LICENSE)). Componentes de terceiros e suas licenças, incluindo o motor de bloqueio **adblock-rust (MPL-2.0)** da Brave Software, estão em [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

Falhas de segurança: veja [`SECURITY.md`](SECURITY.md).

Repositório: https://github.com/DizzySFz/Aero-Browser
