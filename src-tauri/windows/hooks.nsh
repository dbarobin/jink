; Remove the browser registration, except when an update replaces the files.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\jink.exe" --unregister'
  ${EndIf}
!macroend
