; Limusic fork setup. This install is separate from the upstream app:
; - its own installation folder, Start menu entry and uninstall record
; - its own limusic-myagosec:// protocol handler
; - it never changes or uninstalls the original Limusic application.
;
; The app updates itself by running the next setup with /S /UPDATE and quitting.

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define NAME "Limusic (mYagoSec)"
!define DIR "Limusic mYagoSec"
!define EXE "limusic-native.exe"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\LimusicMyagoSec"
!define LINK_KEY "Software\Classes\limusic-myagosec"

Name "${NAME}"
OutFile "${OUT}"
BrandingText "${NAME} ${VERSION}"
InstallDir "$LOCALAPPDATA\Programs\${DIR}"
InstallDirRegKey HKCU "${UNINST_KEY}" "InstallLocation"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var Update

!macro WAIT_FOR_APP un
Function ${un}WaitForApp
  StrCpy $R0 0
  loop:
    IfFileExists "$INSTDIR\${EXE}" 0 free
    ClearErrors
    FileOpen $R1 "$INSTDIR\${EXE}" a
    IfErrors busy
    FileClose $R1
    Goto free
  busy:
    IfSilent wait
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Close ${NAME}, then press Retry." IDRETRY loop
    Quit
  wait:
    IntOp $R0 $R0 + 1
    IntCmp $R0 60 0 +3 0
      SetErrorLevel 2
      Quit
    Sleep 500
    Goto loop
  free:
FunctionEnd
!macroend
!insertmacro WAIT_FOR_APP ""
!insertmacro WAIT_FOR_APP "un."

; The fork registers only its private URI scheme. The upstream limusic:// handler is untouched.
!macro OPEN_LINKS_WITH exe
  WriteRegStr HKCU "${LINK_KEY}" "" "URL:${NAME}"
  WriteRegStr HKCU "${LINK_KEY}" "URL Protocol" ""
  WriteRegStr HKCU "${LINK_KEY}\DefaultIcon" "" '"${exe}",0'
  WriteRegStr HKCU "${LINK_KEY}\shell\open\command" "" '"${exe}" "%1"'
!macroend

Function .onInit
  StrCpy $Update 0
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/UPDATE" $R1
  ${IfNot} ${Errors}
    StrCpy $Update 1
  ${EndIf}
FunctionEnd

Section
  Call WaitForApp
  SetOutPath "$INSTDIR"
  File "${SRC}\limusic-native.exe"
  File "${SRC}\limusic-login.exe"
  File "${SRC}\limusic-loop-test.exe"
  File "${SRC}\Test-LoopPlayer.ps1"
  File "${SRC}\libmpv-2.dll"
  File "${SRC}\vcruntime140.dll"
  File "${SRC}\vcruntime140_1.dll"
  File "${SRC}\msvcp140.dll"
  File "${SRC}\msvcp140_1.dll"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${EXE}"
  !insertmacro OPEN_LINKS_WITH "$INSTDIR\${EXE}"

  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "mYagoSec"
  WriteRegStr HKCU "${UNINST_KEY}" "URLInfoAbout" "https://github.com/mYagoSec/limusic"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" $0

  ${If} $Update == 1
    Exec '"$INSTDIR\${EXE}"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  Call un.WaitForApp
  Delete "$INSTDIR\limusic-native.exe"
  Delete "$INSTDIR\limusic-login.exe"
  Delete "$INSTDIR\limusic-loop-test.exe"
  Delete "$INSTDIR\Test-LoopPlayer.ps1"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\vcruntime140.dll"
  Delete "$INSTDIR\vcruntime140_1.dll"
  Delete "$INSTDIR\msvcp140.dll"
  Delete "$INSTDIR\msvcp140_1.dll"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NAME}.lnk"

  ReadRegStr $0 HKCU "${LINK_KEY}\shell\open\command" ""
  ${If} $0 == '"$INSTDIR\${EXE}" "%1"'
    DeleteRegKey HKCU "${LINK_KEY}"
  ${EndIf}
  ; Remove only this fork's own startup and notification registrations.
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "limusic-myagosec"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\com.myagosec.limusic"
  DeleteRegKey HKCU "${UNINST_KEY}"
SectionEnd
