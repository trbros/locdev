; Steps LocDev adds to Tauri's NSIS installer.

; The daemon outlives the app window and Windows can't replace a running
; program: without this, installing over a running LocDev stops at
; "Error opening file for writing: locdevd.exe".
!macro LOCDEV_STOP_DAEMON
  ${If} ${FileExists} "$INSTDIR\locdev.exe"
    nsExec::Exec '"$INSTDIR\locdev.exe" stop'
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro LOCDEV_STOP_DAEMON
!macroend

; The app put its folder on the user's Path; an update keeps it.
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro LOCDEV_STOP_DAEMON
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\locdev.exe"
    nsExec::Exec '"$INSTDIR\locdev.exe" unlink'
    Pop $0
  ${EndIf}
!macroend
