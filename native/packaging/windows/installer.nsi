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
!define KILL_MAIN_PROCESS_COMMAND "JAB0AGEAcgBnAGUAdAAgAD0AIAAkAGUAbgB2ADoATABJAE0AVQBTAEkAQwBfAFQAQQBSAEcARQBUAAoARwBlAHQALQBDAGkAbQBJAG4AcwB0AGEAbgBjAGUAIAAtAEMAbABhAHMAcwBOAGEAbQBlACAAVwBpAG4AMwAyAF8AUAByAG8AYwBlAHMAcwAgAC0ARgBpAGwAdABlAHIAIAAiAE4AYQBtAGUAPQAnAGwAaQBtAHUAcwBpAGMALQBuAGEAdABpAHYAZQAuAGUAeABlACcAIgAgAHwACgAgACAAIAAgAFcAaABlAHIAZQAtAE8AYgBqAGUAYwB0ACAAewAgACQAXwAuAEUAeABlAGMAdQB0AGEAYgBsAGUAUABhAHQAaAAgAC0AaQBlAHEAIAAkAHQAYQByAGcAZQB0ACAAfQAgAHwACgAgACAAIAAgAEYAbwByAEUAYQBjAGgALQBPAGIAagBlAGMAdAAgAHsAIAAmACAAIgAkAGUAbgB2ADoAUwB5AHMAdABlAG0AUgBvAG8AdABcAFMAeQBzAHQAZQBtADMAMgBcAHQAYQBzAGsAawBpAGwAbAAuAGUAeABlACIAIAAvAFAASQBEACAAJABfAC4AUAByAG8AYwBlAHMAcwBJAGQAIAAvAFQAIAAvAEYAIAB8ACAATwB1AHQALQBOAHUAbABsACAAfQAKAA=="

Name "${NAME}"
OutFile "${OUT}"
BrandingText "${NAME} ${VERSION}"
InstallDir "$LOCALAPPDATA\Programs\${DIR}"
InstallDirRegKey HKCU "${UNINST_KEY}" "InstallLocation"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
Page custom InstallRunningPage InstallRunningPageLeave
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Var Update
Var RunningDialog
Var RunningStatus
Var KillRunningButton

Function IsMainAppBusy
  StrCpy $R7 0
  IfFileExists "$INSTDIR\${EXE}" 0 done
  ClearErrors
  FileOpen $R8 "$INSTDIR\${EXE}" a
  IfErrors busy
  FileClose $R8
  Goto done
  busy:
    StrCpy $R7 1
  done:
  Push $R7
FunctionEnd

Function InstallRunningPage
  Call IsMainAppBusy
  Pop $R0
  StrCmp $R0 1 showPage
  Abort

  showPage:
    nsDialogs::Create 1018
    Pop $RunningDialog
    StrCmp $RunningDialog error pageError

    ${NSD_CreateLabel} 0 0 100% 28u "Limusic is currently running. It must be closed before the installer can replace its files."
    Pop $RunningStatus
    ${NSD_CreateButton} 0 40u 100% 14u "Kill Limusic and continue"
    Pop $KillRunningButton
    ${NSD_OnClick} $KillRunningButton KillRunningProcess
    nsDialogs::Show
    Goto pageDone

  pageError:
    Abort
  pageDone:
FunctionEnd

Function KillMainApp
  ; Restrict termination to the process whose executable path is this fork's install path.
  ; This avoids killing the upstream app if it shares the same image filename.
  System::Call 'Kernel32::SetEnvironmentVariableW(w, w) i ("LIMUSIC_TARGET", "$INSTDIR\${EXE}").r9'
  StrCmp $R9 0 killMainDone
  nsExec::ExecToLog '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -EncodedCommand ${KILL_MAIN_PROCESS_COMMAND}'
  Pop $R8
  System::Call 'Kernel32::SetEnvironmentVariableW(w, p) i ("LIMUSIC_TARGET", 0).r9'
  killMainDone:
FunctionEnd

Function KillRunningProcess
  Pop $R0
  Call KillMainApp
  Sleep 500
  Call IsMainAppBusy
  Pop $R2
  StrCmp $R2 0 appStopped
  ${NSD_SetText} $RunningStatus "Limusic is still running. Try Kill again or cancel setup."
  Goto killDone

  appStopped:
    ${NSD_SetText} $RunningStatus "Limusic was closed. Click Next to continue."
  killDone:
FunctionEnd

Function InstallRunningPageLeave
  Call IsMainAppBusy
  Pop $R0
  StrCmp $R0 0 pageLeaveDone
  MessageBox MB_OK|MB_ICONEXCLAMATION "Limusic is still running. Use the Kill Limusic and continue button before proceeding."
  Abort
  pageLeaveDone:
FunctionEnd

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
    !if "${un}" == ""
      StrCmp $R0 0 askKill
      MessageBox MB_OK|MB_ICONSTOP "Limusic is still running and could not be closed. Close it manually, then restart setup."
      Quit
      askKill:
        StrCpy $R0 1
        MessageBox MB_YESNO|MB_ICONEXCLAMATION "Limusic is still running. Kill its process and continue installing?" IDYES killProcess
        Quit
      killProcess:
        Call KillMainApp
        Sleep 500
        Goto loop
    !else
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Close ${NAME}, then press Retry." IDRETRY loop
      Quit
    !endif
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
