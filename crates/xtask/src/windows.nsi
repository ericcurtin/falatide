; SPDX-License-Identifier: Apache-2.0
; Installs for the current user only, so it asks for no administrator rights.
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Falatide"
!define WEBVIEW "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "Falatide"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Falatide"
InstallDirRegKey HKCU "Software\Falatide" "Folder"
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText "Falatide ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Falatide"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "Falatide setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Apache-2.0"

!define MUI_ICON "falatide.ico"
!define MUI_UNICON "falatide.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\Falatide.exe"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Portuguese"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "SpanishInternational"

LangString WEBVIEW_GET ${LANG_ENGLISH} "Downloading the Microsoft WebView2 runtime..."
LangString WEBVIEW_GET ${LANG_PORTUGUESE} "A transferir o Microsoft WebView2 Runtime..."
LangString WEBVIEW_GET ${LANG_PORTUGUESEBR} "Baixando o Microsoft WebView2 Runtime..."
LangString WEBVIEW_GET ${LANG_SPANISHINTERNATIONAL} "Descargando Microsoft WebView2 Runtime..."
LangString WEBVIEW_BAD ${LANG_ENGLISH} "Falatide needs the Microsoft WebView2 runtime, which could not be installed. Connect to the internet and run this setup again."
LangString WEBVIEW_BAD ${LANG_PORTUGUESE} "O Falatide precisa do Microsoft WebView2 Runtime, que não foi possível instalar. Ligue-se à internet e execute de novo este instalador."
LangString WEBVIEW_BAD ${LANG_PORTUGUESEBR} "O Falatide precisa do Microsoft WebView2 Runtime, que não pôde ser instalado. Conecte-se à internet e execute este instalador de novo."
LangString WEBVIEW_BAD ${LANG_SPANISHINTERNATIONAL} "Falatide necesita Microsoft WebView2 Runtime, que no se ha podido instalar. Conéctese a internet y ejecute de nuevo este instalador."

; Leaves the version of the runtime in $0, or nothing.
Function FindWebView
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW}" "pv"
  StrCmp $0 "" 0 found
  ReadRegStr $0 HKLM "SOFTWARE\${WEBVIEW}" "pv"
  StrCmp $0 "" 0 found
  ReadRegStr $0 HKCU "Software\${WEBVIEW}" "pv"
found:
  StrCmp $0 "0.0.0.0" 0 +2
  StrCpy $0 ""
FunctionEnd

Function .onInit
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_ICONSTOP "Falatide needs Windows 10 or later." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Section
  SetOutPath "$INSTDIR"
  ; An old copy that still runs would block the new file.
  nsExec::Exec 'taskkill /IM Falatide.exe'
  Pop $0
  Sleep 300
  File "Falatide.exe"
  File "LICENSE.txt"
  File "NOTICE.txt"
  File "CRATES.txt"
  CreateShortcut "$SMPROGRAMS\Falatide.lnk" "$INSTDIR\Falatide.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "Software\Falatide" "Folder" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Falatide"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Falatide.exe"
  WriteRegStr HKCU "${KEY}" "Publisher" "The Falatide authors"
  WriteRegStr HKCU "${KEY}" "URLInfoAbout" "${HOME}"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0

  Call FindWebView
  StrCmp $0 "" 0 done
  DetailPrint "$(WEBVIEW_GET)"
  InitPluginsDir
  ${DisableX64FSRedirection}
  nsExec::Exec '"$SYSDIR\curl.exe" -fsSL --retry 3 -o "$PLUGINSDIR\webview2.exe" "https://go.microsoft.com/fwlink/p/?LinkId=2124703"'
  Pop $0
  ${EnableX64FSRedirection}
  ExecWait '"$PLUGINSDIR\webview2.exe" /silent /install'
  Call FindWebView
  StrCmp $0 "" 0 done
  MessageBox MB_ICONEXCLAMATION "$(WEBVIEW_BAD)" /SD IDOK
done:
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM Falatide.exe'
  Pop $0
  Sleep 300
  Delete "$INSTDIR\Falatide.exe"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\NOTICE.txt"
  Delete "$INSTDIR\CRATES.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Falatide.lnk"
  DeleteRegKey HKCU "${KEY}"
  DeleteRegKey HKCU "Software\Falatide"
SectionEnd
