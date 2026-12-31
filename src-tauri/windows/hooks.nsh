; 4.0.0 used the package name as the Windows product name, so the desktop
; and Start menu shortcuts were chrome-ec-control.lnk. Remove that install
; and leftover shortcuts when upgrading to the ChromeEC Control display name.

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R8 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\chrome-ec-control" "UninstallString"
  ${If} $R8 == ""
    ReadRegStr $R8 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\chrome-ec-control" "UninstallString"
  ${EndIf}
  ${If} $R8 != ""
    ExecWait '$R8 /S'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Delete "$DESKTOP\chrome-ec-control.lnk"
  Delete "$SMPROGRAMS\chrome-ec-control.lnk"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$DESKTOP\chrome-ec-control.lnk"
  Delete "$SMPROGRAMS\chrome-ec-control.lnk"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "chrome-ec-control"
!macroend
