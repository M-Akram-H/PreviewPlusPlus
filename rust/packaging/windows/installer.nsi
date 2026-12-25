; The installer for Windows. Everything goes into the folder of the user, so nobody needs to be an
; administrator, and the app can update itself: it runs a newer installer with /S.
;
;   makensis -DVERSION=0.4.0 -DPROGRAMS=target\release -DOUTPUT=packages packaging\windows\installer.nsi
;
; `build.ps1` next to this file does all of it.

Unicode true
ManifestDPIAware true
ManifestSupportedOS Win10
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include WinMessages.nsh
!include file-types.nsh

!ifndef VERSION
  !error "Which version is it? makensis -DVERSION=0.4.0 …"
!endif
!ifndef PROGRAMS
  !define PROGRAMS "..\..\target\release"
!endif
!ifndef OUTPUT
  !define OUTPUT "..\..\packages"
!endif
; Installed apps look for exactly this name, see crates/update/src/install/windows.rs.
!define ARCH "x86_64"
!define SETUP "previewplusplus-${VERSION}-${ARCH}-setup.exe"

!define APP "Preview++"
!define PROGRAM "previewplusplus.exe"
!define WEBSITE "https://github.com/M-Akram-H/PreviewPlusPlus-Rust"
!define ROOT "..\.."
!define CLASSES "Software\Classes"
!define CHOICES "Software\Preview++"
!define DOCUMENT "PreviewPlusPlus.Document"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Preview++"
; The part of Windows that shows web pages. The number is Microsoft's name for it.
!define WEBVIEW "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Name "${APP}"
OutFile "${OUTPUT}\${SETUP}"
InstallDir "$LOCALAPPDATA\Programs\Preview++"
InstallDirRegKey HKCU "${CHOICES}" "Folder"
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "GPL-3.0-or-later"

; Pages

!define MUI_ICON "previewplusplus.ico"
!define MUI_UNICON "previewplusplus.ico"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_SMALLDESC
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${PROGRAM}"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"

; Windows does not let anyone replace a program that runs, but it can get another name. A later
; installation removes it.
!macro MoveAway FILE
  Delete "$INSTDIR\${FILE}"
  ${If} ${FileExists} "$INSTDIR\${FILE}"
    GetTempFileName $0 "$INSTDIR"
    Delete "$0"
    Rename "$INSTDIR\${FILE}" "$0.old"
    ${If} ${FileExists} "$INSTDIR\${FILE}"
      DetailPrint "${FILE} is in use."
      SetErrorLevel 2
      Abort
    ${EndIf}
  ${EndIf}
!macroend

Section "${APP}" SEC_APP
  SectionIn RO
  SetOutPath "$INSTDIR"
  Delete "$INSTDIR\*.old"
  !insertmacro MoveAway "${PROGRAM}"
  !insertmacro MoveAway "ppp.exe"
  File "${PROGRAMS}\previewplusplus.exe"
  File "${PROGRAMS}\ppp.exe"
  File "${ROOT}\LICENSE"
  File "${ROOT}\NOTICE.txt"
  File "${PROGRAMS}\THIRD-PARTY-LICENSES.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${PROGRAM}"

  ; "Apps" in the settings of Windows
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\${PROGRAM}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Preview++ contributors"
  WriteRegStr HKCU "${UNINSTALL}" "URLInfoAbout" "${WEBSITE}"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1

  ; Links that begin with `previewplusplus:`
  WriteRegStr HKCU "${CLASSES}\previewplusplus" "" "URL:${APP}"
  WriteRegStr HKCU "${CLASSES}\previewplusplus" "URL Protocol" ""
  WriteRegStr HKCU "${CLASSES}\previewplusplus\DefaultIcon" "" "$INSTDIR\${PROGRAM}"
  WriteRegStr HKCU "${CLASSES}\previewplusplus\shell\open\command" "" '"$INSTDIR\${PROGRAM}" "%1"'

  ; "Open with". No other app loses a file to this one before the user says so.
  WriteRegStr HKCU "${CLASSES}\Applications\${PROGRAM}" "FriendlyAppName" "${APP}"
  WriteRegStr HKCU "${CLASSES}\Applications\${PROGRAM}\shell\open\command" "" '"$INSTDIR\${PROGRAM}" "%1"'
  WriteRegStr HKCU "${CLASSES}\${DOCUMENT}" "" "${APP}"
  WriteRegStr HKCU "${CLASSES}\${DOCUMENT}\DefaultIcon" "" "$INSTDIR\${PROGRAM}"
  WriteRegStr HKCU "${CLASSES}\${DOCUMENT}\shell\open\command" "" '"$INSTDIR\${PROGRAM}" "%1"'
  WriteRegStr HKCU "${CHOICES}\Capabilities" "ApplicationName" "${APP}"
  WriteRegStr HKCU "${CHOICES}\Capabilities" "ApplicationDescription" "Reads and annotates PDFs, notes, books, pictures and code"
  WriteRegStr HKCU "${CHOICES}\Capabilities\URLAssociations" "previewplusplus" "previewplusplus"
  WriteRegStr HKCU "Software\RegisteredApplications" "${APP}" "${CHOICES}\Capabilities"
  !macro Offer TYPE
    WriteRegStr HKCU "${CLASSES}\Applications\${PROGRAM}\SupportedTypes" ".${TYPE}" ""
    WriteRegStr HKCU "${CLASSES}\.${TYPE}\OpenWithProgids" "${DOCUMENT}" ""
    WriteRegStr HKCU "${CHOICES}\Capabilities\FileAssociations" ".${TYPE}" "${DOCUMENT}"
  !macroend
  !insertmacro ForEachType Offer

  WriteRegStr HKCU "${CHOICES}" "Folder" "$INSTDIR"
SectionEnd

Section "Shortcut on the desktop" SEC_DESKTOP
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${PROGRAM}"
SectionEnd

Section '"Open with ${APP}" for all files and folders' SEC_MENU
  !macro AddToMenu OF WHAT
    WriteRegStr HKCU "${CLASSES}\${OF}\shell\PreviewPlusPlus" "" "Open with ${APP}"
    WriteRegStr HKCU "${CLASSES}\${OF}\shell\PreviewPlusPlus" "Icon" "$INSTDIR\${PROGRAM}"
    WriteRegStr HKCU "${CLASSES}\${OF}\shell\PreviewPlusPlus\command" "" '"$INSTDIR\${PROGRAM}" "${WHAT}"'
  !macroend
  !insertmacro AddToMenu "*" "%1"
  !insertmacro AddToMenu "Directory" "%1"
  !insertmacro AddToMenu "Directory\Background" "%V"
SectionEnd

Section "ppp in every terminal" SEC_PATH
  nsExec::Exec '"$INSTDIR\ppp.exe" --add-to-path'
  Pop $0
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=2000
SectionEnd

; What was chosen, for the next version. What is no longer wanted goes away.
!macro Remember SECTION NAME
  ${If} ${SectionIsSelected} ${SECTION}
    WriteRegDWORD HKCU "${CHOICES}" "${NAME}" 1
  ${Else}
    WriteRegDWORD HKCU "${CHOICES}" "${NAME}" 0
    Call Remove${NAME}
  ${EndIf}
!macroend
!macro Recall SECTION NAME
  ClearErrors
  ReadRegDWORD $0 HKCU "${CHOICES}" "${NAME}"
  ${IfNot} ${Errors}
  ${AndIf} $0 = 0
    !insertmacro UnselectSection ${SECTION}
  ${EndIf}
!macroend

!macro Removals UN
  Function ${UN}RemoveDesktop
    Delete "$DESKTOP\${APP}.lnk"
  FunctionEnd
  Function ${UN}RemoveMenu
    DeleteRegKey HKCU "${CLASSES}\*\shell\PreviewPlusPlus"
    DeleteRegKey HKCU "${CLASSES}\Directory\shell\PreviewPlusPlus"
    DeleteRegKey HKCU "${CLASSES}\Directory\Background\shell\PreviewPlusPlus"
  FunctionEnd
  Function ${UN}RemovePath
    nsExec::Exec '"$INSTDIR\ppp.exe" --remove-from-path'
    Pop $0
    SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=2000
  FunctionEnd
  ; Explorer reads the kinds of files again.
  Function ${UN}TellExplorer
    System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
  FunctionEnd
!macroend
!insertmacro Removals ""
!insertmacro Removals "un."

Section "-After"
  !insertmacro Remember ${SEC_DESKTOP} "Desktop"
  !insertmacro Remember ${SEC_MENU} "Menu"
  !insertmacro Remember ${SEC_PATH} "Path"
  Call TellExplorer
  Call NeedWebView
SectionEnd

; Windows 11 has it, and nearly every Windows 10 by now.
Function NeedWebView
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WEBVIEW}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKLM "SOFTWARE\${WEBVIEW}" "pv"
  ${EndIf}
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\${WEBVIEW}" "pv"
  ${EndIf}
  ${If} $0 != ""
  ${AndIf} $0 != "0.0.0.0"
    Return
  ${EndIf}
  !if /FileExists "MicrosoftEdgeWebview2Setup.exe"
    DetailPrint "Installing WebView2 from Microsoft, which shows the windows of ${APP}…"
    InitPluginsDir
    File "/oname=$PLUGINSDIR\webview.exe" "MicrosoftEdgeWebview2Setup.exe"
    ExecWait '"$PLUGINSDIR\webview.exe" /silent /install' $0
    ${If} $0 == 0
      Return
    ${EndIf}
  !endif
  MessageBox MB_YESNO|MB_ICONINFORMATION "${APP} needs WebView2 from Microsoft, which this computer does not have yet. Open the page where it can be downloaded?" /SD IDNO IDNO +2
    ExecShell "open" "https://developer.microsoft.com/microsoft-edge/webview2/#download"
FunctionEnd

Function .onInit
  ; 32-bit programs, as this installer is one, see another registry otherwise.
  SetRegView 64
  !insertmacro Recall ${SEC_DESKTOP} "Desktop"
  !insertmacro Recall ${SEC_MENU} "Menu"
  !insertmacro Recall ${SEC_PATH} "Path"
  ; Someone who has thrown the shortcut away does not want it back with every update.
  ClearErrors
  ReadRegStr $0 HKCU "${CHOICES}" "Folder"
  ${IfNot} ${Errors}
  ${AndIfNot} ${FileExists} "$DESKTOP\${APP}.lnk"
    !insertmacro UnselectSection ${SEC_DESKTOP}
  ${EndIf}
FunctionEnd

LangString ABOUT_APP ${LANG_ENGLISH} "The app and the command ppp."
LangString ABOUT_APP ${LANG_GERMAN} "Die App und der Befehl ppp."
LangString ABOUT_DESKTOP ${LANG_ENGLISH} "${APP} is in the Start menu in any case."
LangString ABOUT_DESKTOP ${LANG_GERMAN} "Im Startmenü steht ${APP} auf jeden Fall."
LangString ABOUT_MENU ${LANG_ENGLISH} "Right-click any file or folder in Explorer to open it."
LangString ABOUT_MENU ${LANG_GERMAN} "Öffnet jede Datei und jeden Ordner mit einem Rechtsklick im Explorer."
LangString ABOUT_PATH ${LANG_ENGLISH} "Type ppp in a terminal to open, search and read documents."
LangString ABOUT_PATH ${LANG_GERMAN} "Der Befehl ppp öffnet, durchsucht und liest Dokumente im Terminal."
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_APP} $(ABOUT_APP)
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_DESKTOP} $(ABOUT_DESKTOP)
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_MENU} $(ABOUT_MENU)
  !insertmacro MUI_DESCRIPTION_TEXT ${SEC_PATH} $(ABOUT_PATH)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; Settings, highlights in books and the list of workspaces stay, in case the app comes back.
Section "Uninstall"
  SetRegView 64
  again:
  Delete "$INSTDIR\${PROGRAM}"
  ${If} ${FileExists} "$INSTDIR\${PROGRAM}"
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP} is still open. Please close it first." /SD IDCANCEL IDRETRY again
    SetErrorLevel 2
    Abort
  ${EndIf}
  Call un.RemovePath
  Call un.RemoveMenu
  Call un.RemoveDesktop
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$INSTDIR\ppp.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\NOTICE.txt"
  Delete "$INSTDIR\THIRD-PARTY-LICENSES.txt"
  Delete "$INSTDIR\*.old"
  Delete "$INSTDIR\uninstall.exe"
  ; Only if it is empty, because it can be any folder that the user has chosen.
  RMDir "$INSTDIR"

  !macro Withdraw TYPE
    DeleteRegValue HKCU "${CLASSES}\.${TYPE}\OpenWithProgids" "${DOCUMENT}"
    DeleteRegKey /ifempty HKCU "${CLASSES}\.${TYPE}\OpenWithProgids"
    DeleteRegKey /ifempty HKCU "${CLASSES}\.${TYPE}"
  !macroend
  !insertmacro ForEachType Withdraw
  DeleteRegKey HKCU "${CLASSES}\Applications\${PROGRAM}"
  DeleteRegKey HKCU "${CLASSES}\${DOCUMENT}"
  DeleteRegKey HKCU "${CLASSES}\previewplusplus"
  DeleteRegValue HKCU "Software\RegisteredApplications" "${APP}"
  DeleteRegKey HKCU "${CHOICES}"
  DeleteRegKey HKCU "${UNINSTALL}"
  Call un.TellExplorer
SectionEnd
