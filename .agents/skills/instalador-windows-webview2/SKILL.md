---
name: instalador-windows-webview2
description: Empacota o Aero em instalador Windows pt-BR (Inno Setup 7) por usuário sem exigir administrador, detectando o WebView2 Runtime oficial e oferecendo instalação apenas se faltar, além de desinstalador limpo. Use no M5.
---

# Instalador Windows e WebView2 Runtime (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero).

## Procedimento
1. Usar `Inno Setup 7` (`ISCC.exe`) instalado localmente, idioma pt-BR (`BrazilianPortuguese.isl` ou tradução completa embutida).
2. Instalar por usuário (`PrivilegesRequired=lowest`, `{localappdata}\Programs\Aero`) para não exigir administrador.
3. Detectar WebView2 Runtime nas chaves oficiais (`{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}` em HKLM WOW6432Node, HKLM e HKCU) e verificar versão mínima.
4. Se faltar, explicar em pt-BR o que é o WebView2 Runtime e oferecer baixar/executar o bootstrapper oficial da Microsoft (nunca embutir Chromium escondido). Se o usuário recusar, explicar e abortar sem deixar arquivos.
5. Atalhos na área de trabalho e Menu Iniciar somente por escolha do usuário.
6. Registrar `RegisteredApplications` / `StartMenuInternet` para o Windows listar o Aero como opção de navegador sem forçar troca de padrão.
7. Desinstalador pergunta se mantém ou apaga o perfil/dados do usuário e não deixa processo, serviço ou tarefa agendada.
