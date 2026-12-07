; Crake's installer for Windows (scripts/build-windows-installer.sh builds
; it with NSIS): Program Files\Crake with openconnect, and OpenVPN and its
; two drivers (tap-windows6 is openconnect's too), beside it (their licences and where their
; source is, too; the drivers into Windows' driver store), craked as an automatic
; service, a Start menu entry, and an entry in Installed apps. Installing
; over an older Crake stops its service first. Uninstalling stops and
; removes the service and the programs, then does as the person chose on
; its page "What Crake kept" (the user, 2026-12-06: "there should be an
; uninstall step to remove the tunnels too"): keep their tunnels, sign-ins
; and log (selected first, as apt's remove; a silent uninstall always
; keeps; `/S /PURGE` removes), or remove them too (as apt's purge). IT's
; files stay either way.
; Unsigned: signing is decided before a release (CLAUDE.md).
;
;   makensis -DVERSION=0.1.0 -DARCH=amd64|arm64 -DSRC=<staged files> -DOUT=<setup.exe> crake.nsi
;
; One installer per architecture: x64 drivers never load on Windows on
; ARM64 (which runs x64 programs emulated, not drivers), so each refuses
; the other's Windows.

Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"

Name "Crake"
OutFile "${OUT}"
InstallDir "$PROGRAMFILES64\Crake"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
BrandingText "Dorhawk Software"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Crake"
VIAddVersionKey "CompanyName" "Dorhawk Software"
VIAddVersionKey "FileDescription" "Crake installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "GPL-3.0-or-later"

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Crake"

; Modern UI (MUI2): a welcome page, the folder page, progress, and a finish
; page that can open Crake. Crake's own icon throughout.
!define MUI_ICON "${SRC}\crake.ico"
!define MUI_UNICON "${SRC}\crake.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Crake"
!define MUI_WELCOMEPAGE_TEXT "Crake connects to your VPNs but routes nothing by default. It learns, per host, what needs a tunnel and sends only that through, telling you each time.$\r$\n$\r$\nThis will install Crake, with openconnect and OpenVPN beside it, and run it as a background service."
!define MUI_FINISHPAGE_RUN "$INSTDIR\crake.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open Crake"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!define MUI_FINISHPAGE_TEXT "Crake is installed and running in the notification area. Click the bird to open it and add a tunnel."

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
; Started by Crake's "Install now" (/OPENCRAKE): "Open Crake" ticked, so the
; new Crake comes back as the old one was (design/proposals/update-notification.html).
!define MUI_PAGE_CUSTOMFUNCTION_SHOW FinishShow
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
UninstPage custom un.KeptPage un.KeptPageLeave
!insertmacro MUI_UNPAGE_INSTFILES

; The person's choice on "What Crake kept": ${BST_CHECKED} to remove it.
Var KeepRadio
Var RemoveRadio
Var RemoveKept

!insertmacro MUI_LANGUAGE "English"

!ifndef ARCH
  !define ARCH amd64
!endif

Function FinishShow
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/OPENCRAKE" $1
  ${IfNot} ${Errors}
    SendMessage $mui.FinishPage.Run ${BM_SETCHECK} ${BST_CHECKED} 0
  ${EndIf}
FunctionEnd

Function .onInit
  !if "${ARCH}" == "arm64"
    ${IfNot} ${IsNativeARM64}
      MessageBox MB_OK|MB_ICONSTOP "This is Crake for Windows on ARM. This computer needs Crake for Intel and AMD processors: crake-setup-${VERSION}.exe."
      Abort
    ${EndIf}
  !else
    ${IfNot} ${RunningX64}
      MessageBox MB_OK|MB_ICONSTOP "Crake needs 64-bit Windows."
      Abort
    ${EndIf}
    ${If} ${IsNativeARM64}
      MessageBox MB_OK|MB_ICONSTOP "This computer runs Windows on ARM, which needs Crake for ARM: crake-setup-${VERSION}-arm64.exe. (This one's drivers are for Intel and AMD processors.)"
      Abort
    ${EndIf}
  !endif
  SetRegView 64
FunctionEnd

Function un.onInit
  SetRegView 64
  ; `uninstall.exe /S /PURGE`: removing it all without the page (IT's
  ; scripts, CI's ARM64 test).
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/PURGE" $1
  ${IfNot} ${Errors}
    StrCpy $RemoveKept ${BST_CHECKED}
  ${EndIf}
FunctionEnd

; Two equal choices, keeping selected: reinstalling finds everything.
Function un.KeptPage
  ; /PURGE asked already.
  ${If} $RemoveKept == ${BST_CHECKED}
    Abort
  ${EndIf}
  !insertmacro MUI_HEADER_TEXT "What Crake kept" "Your tunnels, their sign-ins and the log"
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateLabel} 0 0 100% 20u "Your tunnels, their sign-ins and the log are kept on this computer."
  Pop $0
  ${NSD_CreateRadioButton} 0 28u 100% 14u "Keep them, for when Crake is installed again"
  Pop $KeepRadio
  ${NSD_CreateRadioButton} 0 48u 100% 14u "Remove them too: Crake starts afresh next time"
  Pop $RemoveRadio
  ${NSD_Check} $KeepRadio
  nsDialogs::Show
FunctionEnd

Function un.KeptPageLeave
  ${NSD_GetState} $RemoveRadio $RemoveKept
FunctionEnd

Section "Crake"
  ; An older Crake: its app and service stop before their files change.
  ; Its tunnels stay signed in: the flag has the service hand them over to
  ; the new one instead of logging them off (as the Linux packages' upgrade
  ; does; craked ignores a flag older than two minutes).
  nsExec::Exec 'taskkill /IM crake.exe /F'
  ReadEnvStr $1 PROGRAMDATA
  CreateDirectory "$1\Crake\run"
  FileOpen $0 "$1\Crake\run\handover" w
  FileClose $0
  nsExec::Exec 'sc.exe stop craked'
  Sleep 3000

  SetOutPath "$INSTDIR"
  File "${SRC}\crake.exe"
  File "${SRC}\craked.exe"
  File "${SRC}\crake-hook.exe"
  File "${SRC}\crake-hook.js"
  File "${SRC}\crake.ico"
  File "${SRC}\LICENSE.txt"
  ; Afresh: Crake until 0.20.0 had wintun.dll here, which openconnect
  ; would still find (craked's tap-windows6 adapter is found first).
  RMDir /r "$INSTDIR\openconnect"
  SetOutPath "$INSTDIR\openconnect"
  File /r "${SRC}\openconnect\*"
  SetOutPath "$INSTDIR\openvpn"
  File /r "${SRC}\openvpn\*"
  ; The helper for tunnels through another machine: a static Linux binary
  ; the app makes Docker's image of (Docker Desktop's Linux machine).
  RMDir /r "$INSTDIR\crake-link"
  SetOutPath "$INSTDIR\crake-link"
  File /r "${SRC}\crake-link\*"
  SetOutPath "$INSTDIR"

  ; OpenVPN's drivers (signed by Microsoft for OpenVPN Inc.): ovpn-dco, its
  ; build for Windows 11 or 10, and tap-windows6. craked makes each OpenVPN
  ; tunnel's adapter with them. pnputil through Sysnative: this installer is
  ; 32-bit, and System32's 64-bit pnputil is hidden from it otherwise.
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\Windows NT\CurrentVersion" "CurrentBuildNumber"
  StrCpy $1 "Win10"
  IntCmp $0 22000 win11 win10 win11
  win11:
    StrCpy $1 "Win11"
  win10:
  nsExec::ExecToLog '"$WINDIR\Sysnative\pnputil.exe" /add-driver "$INSTDIR\openvpn\ovpn-dco\$1\ovpn-dco.inf" /install'
  nsExec::ExecToLog '"$WINDIR\Sysnative\pnputil.exe" /add-driver "$INSTDIR\openvpn\tap-windows6\OemVista.inf" /install'
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; craked as a service (created once; an upgrade keeps it).
  nsExec::Exec 'sc.exe create craked binPath= "\"$INSTDIR\craked.exe\"" start= auto DisplayName= "Crake"'
  nsExec::Exec 'sc.exe description craked "Routes only what needs a VPN tunnel."'
  nsExec::Exec 'sc.exe failure craked reset= 86400 actions= restart/5000'
  nsExec::Exec 'sc.exe start craked'

  CreateShortcut "$SMPROGRAMS\Crake.lnk" "$INSTDIR\crake.exe" "" "$INSTDIR\crake.ico"

  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayName" "Crake"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  ; Shown as Installed apps' publisher (until 0.22.0 "dorhawk.software",
  ; the domain; the user, 2026-12-07: a name, "Dorhawk Software").
  WriteRegStr HKLM "${UNINSTALL_KEY}" "Publisher" "Dorhawk Software"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "URLInfoAbout" "https://dorhawk.software/crake/"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\crake.ico"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /IM crake.exe /F'
  ; Stopping craked switches every tunnel off.
  nsExec::Exec 'sc.exe stop craked'
  Sleep 3000
  nsExec::Exec 'sc.exe delete craked'
  ${If} $RemoveKept == ${BST_CHECKED}
    ; The sign-ins are in Credential Manager, this user's: crake.exe
    ; forgets them, before it's deleted. (Uninstalling as another account,
    ; an administrator's over a standard user's, can't reach that user's.)
    nsExec::Exec '"$INSTDIR\crake.exe" --forget-sign-ins'
    ; What craked kept (tunnels, profiles, the log, traffic, its own log),
    ; not IT's: managed.d and craked.toml stay.
    ReadEnvStr $1 PROGRAMDATA
    FindFirst $2 $3 "$1\Crake\*"
    ${DoWhile} $3 != ""
      ${If} $3 != "."
      ${AndIf} $3 != ".."
      ${AndIf} $3 != "managed.d"
      ${AndIf} $3 != "craked.toml"
        RMDir /r "$1\Crake\$3"
        Delete "$1\Crake\$3"
      ${EndIf}
      FindNext $2 $3
    ${Loop}
    FindClose $2
    RMDir "$1\Crake"
    ; The app's own: its preferences, the trusted certificates among them,
    ; and its private run folder.
    SetShellVarContext current
    RMDir /r "$LOCALAPPDATA\Crake"
  ${EndIf}
  Delete "$SMPROGRAMS\Crake.lnk"
  RMDir /r "$INSTDIR\openconnect"
  ; The drivers stay in Windows' driver store (with no adapter left, they
  ; do nothing; OpenVPN's own installer may share them).
  RMDir /r "$INSTDIR\openvpn"
  RMDir /r "$INSTDIR\crake-link"
  Delete "$INSTDIR\crake.exe"
  Delete "$INSTDIR\craked.exe"
  Delete "$INSTDIR\crake-hook.exe"
  Delete "$INSTDIR\crake-hook.js"
  Delete "$INSTDIR\crake.ico"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKLM "${UNINSTALL_KEY}"
  ; The notifications' ID Crake registered for the person uninstalling
  ; (sys/windows/app_id.rs).
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\software.dorhawk.Crake"
SectionEnd
