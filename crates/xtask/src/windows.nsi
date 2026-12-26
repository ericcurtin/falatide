; SPDX-License-Identifier: Apache-2.0
; Installs for the current user only, so it asks for no administrator rights.
Unicode true
!include "MUI2.nsh"
!include "WinVer.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"

!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Falatide"

Name "Falatide"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Falatide"
InstallDirRegKey HKCU "Software\Falatide" "Folder"
SetCompressor /SOLID lzma
SetCompressorDictSize 64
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


Function .onInit
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_ICONSTOP "Falatide needs Windows 10 or later." /SD IDOK
    Abort
  ${EndIf}
  ${IfNot} ${IsNativeAMD64}
  ${AndIfNot} ${IsNativeARM64}
    MessageBox MB_ICONSTOP "Falatide needs a 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Section
  SetOutPath "$INSTDIR"
  ; An old copy that still runs would block the new file.
  nsExec::Exec 'taskkill /IM Falatide.exe'
  Pop $0
  Sleep 300
  ${If} ${IsNativeARM64}
    File "/oname=Falatide.exe" "aarch64.exe"
  ${Else}
    File "/oname=Falatide.exe" "x86_64.exe"
  ${EndIf}
  File "LICENSE.txt"
  File "NOTICE.txt"
  File "CRATES.txt"
  RMDir /r "$INSTDIR\assets"
  !if /FileExists "assets\*.*"
    File /r "assets"
  !endif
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
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0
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
  RMDir /r "$INSTDIR\assets"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Falatide.lnk"
  DeleteRegKey HKCU "${KEY}"
  DeleteRegKey HKCU "Software\Falatide"
SectionEnd
