!define DECKHAND_RUN "Software\Microsoft\Windows\CurrentVersion\Run"

; Stop this user's DeckHand tray host and window so their files can be replaced
; or removed. Both are per-user processes; other users' sessions are untouched.
!macro DECKHAND_STOP_RUNNING
  Push $0
  Push $1
  ; NameSamCompatible gives taskkill the domain-qualified account of this token.
  System::Call 'secur32::GetUserNameExW(i 2, w .r0, *i ${NSIS_MAX_STRLEN}) i.r1'
  ${If} $1 != 0
    nsExec::Exec '"$SYSDIR\taskkill.exe" /F /FI "USERNAME eq $0" /IM deckhand-app.exe /IM deckhand-host.exe'
    Pop $1
  ${EndIf}
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  ; An upgrade or repair replaces the running host. The welcome page says DeckHand
  ; closes and restarts, so stop it without another prompt.
  ${If} ${FileExists} "$INSTDIR\deckhand-host.exe"
    !insertmacro DECKHAND_STOP_RUNNING
    ; Fallback if a process survived (e.g. started by another account name form).
    !insertmacro CheckIfAppIsRunning "$INSTDIR\deckhand-host.exe" "DeckHand"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr HKCU "${DECKHAND_RUN}" "DeckHand" '"$INSTDIR\deckhand-host.exe" --host'
  Exec '"$INSTDIR\deckhand-host.exe" --host'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro DECKHAND_STOP_RUNNING
  DeleteRegValue HKCU "${DECKHAND_RUN}" "DeckHand"
!macroend
