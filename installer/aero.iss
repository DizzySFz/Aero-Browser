; Instalador do Aero — Inno Setup 7, por usuário, sem administrador.
; Gerado por scripts\empacotar.ps1 (local e GitHub Actions):
;   ISCC.exe /DAppVersion=0.2.0 /DAppExe=<aero.exe> /DOutDir=<pasta> installer\aero.iss
; Não instala serviço, tarefa agendada nem atualizador em segundo plano.

#ifndef AppVersion
  #error "Passe /DAppVersion=MAIOR.MENOR.CORRECAO"
#endif
#ifndef AppExe
  #define AppExe "..\target\release\aero.exe"
#endif
#ifndef OutDir
  #define OutDir "..\dist"
#endif

[Setup]
AppId={{6C1D2B7E-4F3A-4D8B-9A1E-AE20B0A5E001}
AppName=Aero
AppVersion={#AppVersion}
AppVerName=Aero {#AppVersion}
AppPublisher=Projeto Aero (código aberto)
AppPublisherURL=https://github.com/DizzySFz/Aero-Browser
AppSupportURL=https://github.com/DizzySFz/Aero-Browser/issues
AppUpdatesURL=https://github.com/DizzySFz/Aero-Browser/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoProductVersion={#AppVersion}
VersionInfoDescription=Instalador do navegador Aero
VersionInfoCopyright=João Victor (CamposDev) e colaboradores do Projeto Aero (MIT)
DefaultDirName={localappdata}\Programs\Aero
DefaultGroupName=Aero
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutDir}
OutputBaseFilename=Aero-Setup-x64
SetupIconFile=..\crates\aero\assets\aero.ico
UninstallDisplayIcon={app}\aero.exe
UninstallDisplayName=Aero
LicenseFile=..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na área de trabalho"; GroupDescription: "Atalhos:"; Flags: unchecked

[Files]
Source: "{#AppExe}"; DestDir: "{app}"; DestName: "aero.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Aero"; Filename: "{app}\aero.exe"; Comment: "Navegador Aero"
Name: "{autoprograms}\Aero — Janela privada"; Filename: "{app}\aero.exe"; Parameters: "--private"; Comment: "Navegação privada do Aero"
Name: "{autodesktop}\Aero"; Filename: "{app}\aero.exe"; Tasks: desktopicon

[Registry]
; Registra o Aero como navegador disponível (Configurações › Aplicativos padrão).
; Não troca o navegador padrão: o Windows só muda se o usuário escolher.
Root: HKCU; Subkey: "Software\Classes\AeroHTML"; ValueType: string; ValueData: "Página da Web no Aero"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AeroHTML"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\AeroHTML\DefaultIcon"; ValueType: string; ValueData: """{app}\aero.exe"",0"
Root: HKCU; Subkey: "Software\Classes\AeroHTML\shell\open\command"; ValueType: string; ValueData: """{app}\aero.exe"" --url ""%1"""
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero"; ValueType: string; ValueData: "Aero"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\DefaultIcon"; ValueType: string; ValueData: """{app}\aero.exe"",0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\shell\open\command"; ValueType: string; ValueData: """{app}\aero.exe"""
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Aero"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Navegador leve, sem conta e sem telemetria"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: """{app}\aero.exe"",0"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "AeroHTML"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "AeroHTML"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Aero\Capabilities\StartMenu"; ValueType: string; ValueName: "StartMenuInternet"; ValueData: "Aero"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Aero"; ValueData: "Software\Clients\StartMenuInternet\Aero\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\aero.exe"; Description: "Abrir o Aero agora"; Flags: nowait postinstall skipifsilent
; Atualização feita pelo próprio Aero (/ABRIRAERO): reabre o navegador ao terminar.
Filename: "{app}\aero.exe"; Flags: nowait; Check: DeveReabrirAero

[UninstallDelete]
Type: files; Name: "{app}\aero.old.exe"
Type: files; Name: "{app}\aero.update.tmp"
Type: dirifempty; Name: "{app}"

[Code]
const
  WebView2Guid = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  { Link oficial da Microsoft para o "Evergreen Bootstrapper" do WebView2 Runtime. }
  WebView2Url = 'https://go.microsoft.com/fwlink/p/?LinkId=2124703';
  WebView2Pagina = 'https://developer.microsoft.com/pt-br/microsoft-edge/webview2/';
  { Mínimo aceito: escolha conservadora do projeto (testado com 159.x; o runtime Evergreen
    se atualiza sozinho pelo Windows). }
  WebView2Minimo = '120.0.0.0';

var
  PaginaDownload: TDownloadWizardPage;

function DeveReabrirAero(): Boolean;
begin
  Result := Pos('/ABRIRAERO', Uppercase(GetCmdTail())) > 0;
end;

function VersaoWebView2(): String;
var
  V: String;
begin
  Result := '';
  if RegQueryStringValue(HKLM, 'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\' + WebView2Guid, 'pv', V) and (V <> '') and (V <> '0.0.0.0') then
    Result := V
  else if RegQueryStringValue(HKLM, 'SOFTWARE\Microsoft\EdgeUpdate\Clients\' + WebView2Guid, 'pv', V) and (V <> '') and (V <> '0.0.0.0') then
    Result := V
  else if RegQueryStringValue(HKCU, 'Software\Microsoft\EdgeUpdate\Clients\' + WebView2Guid, 'pv', V) and (V <> '') and (V <> '0.0.0.0') then
    Result := V;
end;

function WebView2Suficiente(): Boolean;
var
  V: String;
  Atual, Minimo: Int64;
begin
  V := VersaoWebView2();
  Result := (V <> '') and StrToVersion(V, Atual) and StrToVersion(WebView2Minimo, Minimo) and (ComparePackedVersion(Atual, Minimo) >= 0);
end;

procedure InitializeWizard();
begin
  PaginaDownload := CreateDownloadPage('Motor do Windows (WebView2)', 'Baixando o WebView2 Runtime oficial da Microsoft…', nil);
end;

{ Baixa do link oficial da Microsoft e roda o instalador do WebView2. }
function InstalarWebView2(): Boolean;
var
  Codigo: Integer;
begin
  Result := False;
  PaginaDownload.Clear;
  PaginaDownload.Add(WebView2Url, 'MicrosoftEdgeWebview2Setup.exe', '');
  PaginaDownload.Show;
  try
    try
      PaginaDownload.Download;
      Exec(ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe'), '/silent /install', '', SW_SHOW, ewWaitUntilTerminated, Codigo);
      Result := WebView2Suficiente();
    except
      Log('Falha ao baixar/instalar WebView2: ' + GetExceptionMessage);
      Result := False;
    end;
  finally
    PaginaDownload.Hide;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Codigo: Integer;
begin
  Result := '';
  if WebView2Suficiente() then
    Exit;
  if WizardSilent() then
  begin
    Result := 'O Aero precisa do Microsoft Edge WebView2 Runtime, que não foi encontrado. Instale pela página oficial: ' + WebView2Pagina;
    Exit;
  end;
  if MsgBox('O Aero usa o motor web do próprio Windows: o Microsoft Edge WebView2 Runtime. Ele não foi encontrado (ou está muito antigo) neste computador.' + #13#10#13#10 +
            'Baixar e instalar agora o WebView2 Runtime oficial da Microsoft?', mbConfirmation, MB_YESNO) = IDYES then
  begin
    if not InstalarWebView2() then
      Result := 'Não foi possível instalar o WebView2 Runtime. Instale pela página oficial da Microsoft (' + WebView2Pagina + ') e rode este instalador de novo. Nada do Aero foi instalado.';
  end
  else
  begin
    if MsgBox('Sem o WebView2 o Aero não abre. Abrir a página oficial da Microsoft para instalar depois?', mbConfirmation, MB_YESNO) = IDYES then
      ShellExec('open', WebView2Pagina, '', '', SW_SHOWNORMAL, ewNoWait, Codigo);
    Result := 'Instalação cancelada: o Aero precisa do Microsoft Edge WebView2 Runtime. Nada foi instalado.';
  end;
end;

{ Pasta de dados do usuário (perfil, favoritos, histórico, cofre de senhas). }
function PastaDados(): String;
begin
  Result := ExpandConstant('{localappdata}\ProjetoAero');
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Apagar: Boolean;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    if not DirExists(PastaDados()) then
      Exit;
    { Silencioso: só apaga dados com /APAGARDADOS. Interativo: pergunta, padrão Não. }
    if UninstallSilent() then
      Apagar := Pos('/APAGARDADOS', Uppercase(GetCmdTail())) > 0
    else
      Apagar := MsgBox('Apagar também seus dados do Aero (favoritos, histórico, senhas salvas e configurações)?' + #13#10#13#10 +
                       'Se escolher Não, eles ficam em ' + PastaDados() + ' para uma futura reinstalação.',
                       mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
    if Apagar then
      DelTree(PastaDados(), True, True, True);
  end;
end;
