Unicode true
ManifestDPIAware true
; Add in `dpiAwareness` `PerMonitorV2` to manifest for Windows 10 1607+
ManifestDPIAwareness PerMonitorV2

!if "{{compression}}" == "none"
  SetCompress off
!else
  ; Set the compression algorithm. We default to LZMA.
  SetCompressor /SOLID "{{compression}}"
!endif

; Keep above !include to stay ahead of any plugin command
{{#if signed_plugins_path}}
!addplugindir "{{signed_plugins_path}}"
{{/if}}

!include MUI2.nsh
!include nsDialogs.nsh
!include FileFunc.nsh
!include x64.nsh
!include WordFunc.nsh
!include "utils.nsh"
!include "FileAssociation.nsh"
!include "Win\COM.nsh"
!include "Win\Propkey.nsh"
!include "Win\RestartManager.nsh"
!include "StrFunc.nsh"
${StrCase}
${StrLoc}

{{#if installer_hooks}}
!include "{{installer_hooks}}"
{{/if}}

!define WEBVIEW2APPGUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

!define MANUFACTURER "{{manufacturer}}"
!define PRODUCTNAME "{{product_name}}"
!define VERSION "{{version}}"
!define VERSIONWITHBUILD "{{version_with_build}}"
!define HOMEPAGE "{{homepage}}"
!define INSTALLMODE "{{install_mode}}"
!define LICENSE "{{license}}"
!define INSTALLERICON "{{installer_icon}}"
!define SIDEBARIMAGE "{{sidebar_image}}"
!define HEADERIMAGE "{{header_image}}"
!define UNINSTALLERICON "{{uninstaller_icon}}"
!define UNINSTALLERHEADERIMAGE "{{uninstaller_header_image}}"
!define MAINBINARYNAME "{{main_binary_name}}"
!define MAINBINARYSRCPATH "{{main_binary_path}}"
!define BUNDLEID "{{bundle_id}}"
!define COPYRIGHT "{{copyright}}"
!define OUTFILE "{{out_file}}"
!define ARCH "{{arch}}"
!define ADDITIONALPLUGINSPATH "{{additional_plugins_path}}"
!define ALLOWDOWNGRADES "{{allow_downgrades}}"
!define DISPLAYLANGUAGESELECTOR "{{display_language_selector}}"
!define INSTALLWEBVIEW2MODE "{{install_webview2_mode}}"
!define WEBVIEW2INSTALLERARGS "{{webview2_installer_args}}"
!define WEBVIEW2BOOTSTRAPPERPATH "{{webview2_bootstrapper_path}}"
!define WEBVIEW2INSTALLERPATH "{{webview2_installer_path}}"
!define MINIMUMWEBVIEW2VERSION "{{minimum_webview2_version}}"
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCTNAME}"
!define MANUKEY "Software\${MANUFACTURER}"
!define MANUPRODUCTKEY "${MANUKEY}\${PRODUCTNAME}"
!define UNINSTALLERSIGNCOMMAND "{{uninstaller_sign_cmd}}"
!define ESTIMATEDSIZE "{{estimated_size}}"
!define STARTMENUFOLDER "{{start_menu_folder}}"

Var PassiveMode
Var UpdateMode
Var NoShortcutMode
Var WixMode
Var SeamlessUpgrade
Var OldMainBinaryName

; Modern single-screen UI state
Var Dialog
Var IconHandle
Var InstallPathInput
Var BrowseFolderBtn
Var DesktopCheckbox
Var CreateDesktopShortcutState
Var LaunchAppCheckbox
Var LaunchAppCheckboxState
Var FontDisplay
Var FontSubtitle
Var FontSection
Var FontBody
Var FontMuted
Var FontBtnPrimary
Var FontBtnSecondary

Name "${PRODUCTNAME}"
Caption "${PRODUCTNAME} Setup"
UninstallCaption "Uninstall ${PRODUCTNAME}"
BrandingText " "
OutFile "${OUTFILE}"

!if "${INSTALLERICON}" != ""
  ReserveFile "${INSTALLERICON}"
!endif

; Append product folder name automatically in folder picker
!define PLACEHOLDER_INSTALL_DIR "placeholder\${PRODUCTNAME}"
InstallDir "${PLACEHOLDER_INSTALL_DIR}"

VIProductVersion "${VERSIONWITHBUILD}"
VIAddVersionKey "ProductName" "${PRODUCTNAME}"
VIAddVersionKey "FileDescription" "${PRODUCTNAME}"
VIAddVersionKey "LegalCopyright" "${COPYRIGHT}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

# additional plugins
!addplugindir "${ADDITIONALPLUGINSPATH}"

; Uninstaller signing command
!if "${UNINSTALLERSIGNCOMMAND}" != ""
  !uninstfinalize '${UNINSTALLERSIGNCOMMAND}'
!endif

; Handle install mode, `perUser`, `perMachine` or `both`
!if "${INSTALLMODE}" == "perMachine"
  RequestExecutionLevel admin
!endif

!if "${INSTALLMODE}" == "currentUser"
  RequestExecutionLevel user
!endif

!if "${INSTALLMODE}" == "both"
  !define MULTIUSER_MUI
  !define MULTIUSER_INSTALLMODE_INSTDIR "${PRODUCTNAME}"
  !define MULTIUSER_INSTALLMODE_COMMANDLINE
  !if "${ARCH}" == "x64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !else if "${ARCH}" == "arm64"
    !define MULTIUSER_USE_PROGRAMFILES64
  !endif
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_KEY "${UNINSTKEY}"
  !define MULTIUSER_INSTALLMODE_DEFAULT_REGISTRY_VALUENAME "CurrentUser"
  !define MULTIUSER_INSTALLMODEPAGE_SHOWUSERNAME
  !define MULTIUSER_INSTALLMODE_FUNCTION RestorePreviousInstallLocation
  !define MULTIUSER_EXECUTIONLEVEL Highest
  !include MultiUser.nsh
!endif

; Installer & Uninstaller icons
!if "${INSTALLERICON}" != ""
  !define MUI_ICON "${INSTALLERICON}"
!endif

!if "${SIDEBARIMAGE}" != ""
  !define MUI_WELCOMEFINISHPAGE_BITMAP "${SIDEBARIMAGE}"
!endif

!if "${HEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
  !define MUI_HEADERIMAGE_RIGHT
  !define MUI_HEADERIMAGE_BITMAP "${HEADERIMAGE}"
!else if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE
  !define MUI_HEADERIMAGE_RIGHT
!endif

!if "${UNINSTALLERHEADERIMAGE}" != ""
  !define MUI_HEADERIMAGE_UNBITMAP "${UNINSTALLERHEADERIMAGE}"
!endif

!if "${UNINSTALLERICON}" != ""
  !define MUI_UNICON "${UNINSTALLERICON}"
!endif

; Define registry key to store installer language
!define MUI_LANGDLL_REGISTRY_ROOT "HKCU"
!define MUI_LANGDLL_REGISTRY_KEY "${MANUPRODUCTKEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Installer Language"

; Modern Light Surface Theme
!define MUI_BGCOLOR "FFFFFF"
!define MUI_HEADER_TRANSPARENT_TEXT
!define MUI_INSTFILESPAGE_PROGRESSBAR "smooth"
ShowInstDetails nevershow
ShowUninstDetails nevershow

; Shared Chrome & Typography Helper (Windows 11 DWM rounded corners + white titlebar + clean footer)
!macro __CADENCE_STYLE_CHROME
  ; DWMWA_WINDOW_CORNER_PREFERENCE=33 (2=Round), CAPTION_COLOR=35 (White), TEXT_COLOR=36 (Slate 900), BORDER_COLOR=34 (Slate 200)
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 33, *i 2, i 4) i .r0'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 35, *i 0x00FFFFFF, i 4) i .r0'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 36, *i 0x002A170F, i 4) i .r0'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 34, *i 0x00F0E8E2, i 4) i .r0'

  ; Hide legacy branding watermark (1028) & Win95 etched divider lines (1035, 1045, 1256)
  GetDlgItem $0 $HWNDPARENT 1028
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1035
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1045
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1256
  ShowWindow $0 ${SW_HIDE}

  ; Apply crisp Segoe UI fonts to action buttons
  CreateFont $FontBtnPrimary "Segoe UI" 9 600
  CreateFont $FontBtnSecondary "Segoe UI" 9 400
  GetDlgItem $0 $HWNDPARENT 1
  SendMessage $0 ${WM_SETFONT} $FontBtnPrimary 1
  GetDlgItem $0 $HWNDPARENT 2
  SendMessage $0 ${WM_SETFONT} $FontBtnSecondary 1
  GetDlgItem $0 $HWNDPARENT 3
  SendMessage $0 ${WM_SETFONT} $FontBtnSecondary 1
!macroend

!macro __CADENCE_HIDE_STANDARD_HEADER
  GetDlgItem $0 $HWNDPARENT 1034
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1037
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1038
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1046
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1018
  ShowWindow $0 ${SW_HIDE}
!macroend

!macro __CADENCE_STYLE_HEADER_TEXT
  CreateFont $FontSection "Segoe UI" 10 600
  CreateFont $FontMuted "Segoe UI" 9 400
  GetDlgItem $0 $HWNDPARENT 1037
  SendMessage $0 ${WM_SETFONT} $FontSection 1
  SetCtlColors $0 "0F172A" "FFFFFF"
  GetDlgItem $0 $HWNDPARENT 1038
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "64748B" "FFFFFF"
!macroend

!macro __CADENCE_INIT_FONTS
  CreateFont $FontDisplay "Segoe UI" 15 600
  CreateFont $FontSubtitle "Segoe UI" 9 400
  CreateFont $FontSection "Segoe UI" 9 600
  CreateFont $FontBody "Segoe UI" 9 400
  CreateFont $FontMuted "Segoe UI" 8 400
!macroend

!macro __CADENCE_LOAD_HERO_ICON ICON_CTRL
  !if "${INSTALLERICON}" != ""
    InitPluginsDir
    File "/oname=$PLUGINSDIR\cadence.ico" "${INSTALLERICON}"
    System::Call "user32::GetDpiForWindow(p $HWNDPARENT) i .r2"
    ${If} $2 <= 0
      StrCpy $2 96
    ${EndIf}
    IntOp $3 48 * $2
    IntOp $3 $3 / 96
    System::Call 'user32::LoadImageW(p 0, w "$PLUGINSDIR\cadence.ico", i 1, i r3, i r3, i 0x0010) p .r4'
    ${If} $4 <> 0
      StrCpy $IconHandle $4
      SendMessage ${ICON_CTRL} 0x0170 $IconHandle 0
    ${EndIf}
  !endif
!macroend

; ============================================================================
; Installer Pages (Streamlined 3-screen modern flow: Setup -> Progress -> Ready)
; ============================================================================

; 1. Single-screen Modern Setup Card (replaces traditional Welcome + Directory + Start Menu wizards)
Page custom ModernSetupShow ModernSetupLeave

Function ModernSetupShow
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}

  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS

  ; Hide < Back button and set primary CTA label
  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1
  ${If} $SeamlessUpgrade = 1
    SendMessage $0 ${WM_SETTEXT} 0 "STR:&Update Now"
  ${Else}
    SendMessage $0 ${WM_SETTEXT} 0 "STR:&Install"
  ${EndIf}

  nsDialogs::Create 1044
  Pop $Dialog
  ${If} $Dialog == error
    Abort
  ${EndIf}
  SetCtlColors $Dialog "0F172A" "FFFFFF"

  ; Top Cadence cobalt accent bar
  ${NSD_CreateLabel} 0u 0u 100% 2u ""
  Pop $0
  SetCtlColors $0 "" "2563EB"

  ; High-DPI application icon
  nsDialogs::CreateControl STATIC ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|0x00000003|0x00000200 0 20u 16u 32u 32u ""
  Pop $0
  SetCtlColors $0 "" "FFFFFF"
  !insertmacro __CADENCE_LOAD_HERO_ICON $0

  ; Headline + version subtitle
  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 62u 15u 250u 18u "Update ${PRODUCTNAME} to v${VERSION}"
  ${Else}
    ${NSD_CreateLabel} 62u 15u 250u 18u "Install ${PRODUCTNAME}"
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontDisplay 1
  SetCtlColors $0 "0F172A" "FFFFFF"

  ${NSD_CreateLabel} 62u 35u 250u 13u "Version ${VERSION}  ·  Shift Reporting & Fair Scheduling"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSubtitle 1
  SetCtlColors $0 "64748B" "FFFFFF"

  ; Hairline separator under hero header
  ${NSD_CreateLabel} 20u 56u 292u 1 ""
  Pop $0
  SetCtlColors $0 "" "E2E8F0"

  ; Value / upgrade preservation description
  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 20u 64u 292u 24u "An earlier installation was detected and will be updated seamlessly. All account sessions, schedules, and local settings remain intact."
  ${Else}
    ${NSD_CreateLabel} 20u 64u 292u 24u "Configures the Cadence desktop app on your device with WebView2 runtime verification, deep-link support, and built-in updates."
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "475569" "FFFFFF"

  ; Install location section
  ${NSD_CreateLabel} 20u 94u 200u 11u "Install location"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSection 1
  SetCtlColors $0 "1E293B" "FFFFFF"

  ${NSD_CreateText} 20u 107u 226u 15u "$INSTDIR"
  Pop $InstallPathInput
  SendMessage $InstallPathInput ${WM_SETFONT} $FontBody 1
  SetCtlColors $InstallPathInput "0F172A" "F8FAFC"

  ${NSD_CreateButton} 250u 107u 62u 15u "Change..."
  Pop $BrowseFolderBtn
  SendMessage $BrowseFolderBtn ${WM_SETFONT} $FontBody 1
  ${NSD_OnClick} $BrowseFolderBtn OnBrowseInstallDir

  ${If} $SeamlessUpgrade = 1
    SendMessage $InstallPathInput ${EM_SETREADONLY} 1 0
    EnableWindow $BrowseFolderBtn 0
  ${EndIf}

  ; Desktop shortcut toggle (only shown when shortcuts are enabled)
  ${NSD_CreateCheckbox} 20u 132u 280u 14u "$(createDesktop)"
  Pop $DesktopCheckbox
  SendMessage $DesktopCheckbox ${WM_SETFONT} $FontBody 1
  SetCtlColors $DesktopCheckbox "0F172A" "FFFFFF"
  ${If} $CreateDesktopShortcutState = 1
    ${NSD_Check} $DesktopCheckbox
  ${EndIf}
  ${If} $NoShortcutMode = 1
  ${OrIf} $UpdateMode = 1
    EnableWindow $DesktopCheckbox 0
  ${EndIf}

  ; Subtle scope footnote
  !if "${INSTALLMODE}" == "perMachine"
    ${NSD_CreateLabel} 20u 156u 292u 14u "System-wide installation  ·  Includes Start Menu integration"
  !else
    ${NSD_CreateLabel} 20u 156u 292u 14u "Per-user installation  ·  No administrator elevation required"
  !endif
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "64748B" "FFFFFF"

  ; Hairline separator above bottom action bar
  ${NSD_CreateLabel} 0u 192u 100% 1 ""
  Pop $0
  SetCtlColors $0 "" "E2E8F0"

  nsDialogs::Show
FunctionEnd

Function OnBrowseInstallDir
  Pop $0
  ${NSD_GetText} $InstallPathInput $1
  nsDialogs::SelectFolderDialog "Select install folder for ${PRODUCTNAME}" "$1"
  Pop $0
  ${If} $0 != "error"
  ${AndIf} $0 != ""
    ${NSD_SetText} $InstallPathInput "$0"
  ${EndIf}
FunctionEnd

Function ModernSetupLeave
  ${If} $SeamlessUpgrade <> 1
    ${NSD_GetText} $InstallPathInput $0
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${EndIf}
  ${EndIf}
  ${NSD_GetState} $DesktopCheckbox $CreateDesktopShortcutState
FunctionEnd

; 2. License Page (only if defined)
!if "${LICENSE}" != ""
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!endif

; 3. Install mode (only if set to `both`)
!if "${INSTALLMODE}" == "both"
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MULTIUSER_PAGE_INSTALLMODE
!endif

; Find a previous WiX installation and set $R6 to its uninstall registry key, or to "" if none.
Function FindWixInstall
  StrCpy $R6 ""
  StrCpy $0 0
  wix_loop:
    EnumRegKey $1 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall" $0
    StrCmp $1 "" wix_loop_done
    IntOp $0 $0 + 1
    ReadRegStr $R0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1" "DisplayName"
    ReadRegStr $R1 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1" "Publisher"
    StrCmp "$R0$R1" "${PRODUCTNAME}${MANUFACTURER}" 0 wix_loop
    ReadRegStr $R0 HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1" "UninstallString"
    ${StrCase} $R1 $R0 "L"
    ${StrLoc} $R0 $R1 "msiexec" ">"
    StrCmp $R0 0 0 wix_loop_done
    StrCpy $R6 "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\$1"
  wix_loop_done:
FunctionEnd

; 4. Hidden Start Menu macro registration (required for MUI_STARTMENU_WRITE_* / GETFOLDER without showing an extra wizard page)
Var AppStartMenuFolder
!define MUI_PAGE_CUSTOMFUNCTION_PRE Skip
!if "${STARTMENUFOLDER}" != ""
  !define MUI_STARTMENUPAGE_DEFAULTFOLDER "${STARTMENUFOLDER}"
!endif
!insertmacro MUI_PAGE_STARTMENU Application $AppStartMenuFolder

; 5. Clean Progress Screen (no raw file-extraction log, no Show Details button, auto-advances on completion)
!define MUI_PAGE_HEADER_TEXT "Installing ${PRODUCTNAME}"
!define MUI_PAGE_HEADER_SUBTEXT "Version ${VERSION} — Configuring files and shortcuts"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW InstFilesShow
!insertmacro MUI_PAGE_INSTFILES

Function InstFilesShow
  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_STYLE_HEADER_TEXT

  FindWindow $1 "#32770" "" $HWNDPARENT
  ${If} $1 <> 0
    SetCtlColors $1 "0F172A" "FFFFFF"
    CreateFont $FontBody "Segoe UI" 9 400
    GetDlgItem $0 $1 1006
    SendMessage $0 ${WM_SETFONT} $FontBody 1
    SetCtlColors $0 "334155" "FFFFFF"
    ; Hide "Show details" button & raw extraction list view
    GetDlgItem $0 $1 1027
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1016
    ShowWindow $0 ${SW_HIDE}
  ${EndIf}
FunctionEnd

; 6. Modern Completion Screen (1-click Finish + optional Launch)
Page custom ModernFinishShow ModernFinishLeave

Function ModernFinishShow
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}

  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS

  ; Hide < Back and Cancel; set Finish primary button
  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 2
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1
  SendMessage $0 ${WM_SETTEXT} 0 "STR:&Finish"

  nsDialogs::Create 1044
  Pop $Dialog
  ${If} $Dialog == error
    Abort
  ${EndIf}
  SetCtlColors $Dialog "0F172A" "FFFFFF"

  ; Top emerald/cobalt completion accent bar
  ${NSD_CreateLabel} 0u 0u 100% 2u ""
  Pop $0
  SetCtlColors $0 "" "2563EB"

  ; High-DPI application icon
  nsDialogs::CreateControl STATIC ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|0x00000003|0x00000200 0 20u 18u 32u 32u ""
  Pop $0
  SetCtlColors $0 "" "FFFFFF"
  !insertmacro __CADENCE_LOAD_HERO_ICON $0

  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 62u 17u 250u 18u "${PRODUCTNAME} updated to v${VERSION}"
  ${Else}
    ${NSD_CreateLabel} 62u 17u 250u 18u "${PRODUCTNAME} is ready"
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontDisplay 1
  SetCtlColors $0 "0F172A" "FFFFFF"

  ${NSD_CreateLabel} 62u 37u 250u 13u "Installation completed cleanly."
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSubtitle 1
  SetCtlColors $0 "64748B" "FFFFFF"

  ${NSD_CreateLabel} 20u 60u 292u 1 ""
  Pop $0
  SetCtlColors $0 "" "E2E8F0"

  ${NSD_CreateLabel} 20u 70u 200u 11u "Installed folder"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSection 1
  SetCtlColors $0 "1E293B" "FFFFFF"

  ${NSD_CreateLabel} 20u 83u 292u 14u "$INSTDIR"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "475569" "FFFFFF"

  ${NSD_CreateLabel} 20u 102u 292u 20u "Shortcuts and protocol handlers are configured. Future desktop releases can update seamlessly while preserving your data."
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "64748B" "FFFFFF"

  ${NSD_CreateCheckbox} 20u 132u 260u 14u "Launch ${PRODUCTNAME} now"
  Pop $LaunchAppCheckbox
  SendMessage $LaunchAppCheckbox ${WM_SETFONT} $FontBody 1
  SetCtlColors $LaunchAppCheckbox "0F172A" "FFFFFF"
  ${NSD_Check} $LaunchAppCheckbox

  ${NSD_CreateLabel} 0u 192u 100% 1 ""
  Pop $0
  SetCtlColors $0 "" "E2E8F0"

  nsDialogs::Show
FunctionEnd

Function ModernFinishLeave
  ${NSD_GetState} $LaunchAppCheckbox $LaunchAppCheckboxState
  ${If} $LaunchAppCheckboxState = ${BST_CHECKED}
    Call RunMainBinary
  ${EndIf}
FunctionEnd

Function RunMainBinary
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
FunctionEnd

; ============================================================================
; Uninstaller Pages (Modernized clean light surface)
; ============================================================================
Var DeleteAppDataCheckbox
Var DeleteAppDataCheckboxState
!define /ifndef WS_EX_LAYOUTRTL 0x00400000

!define MUI_PAGE_HEADER_TEXT "Uninstall ${PRODUCTNAME}"
!define MUI_PAGE_HEADER_SUBTEXT "Remove ${PRODUCTNAME} from your computer"
!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave
!insertmacro MUI_UNPAGE_CONFIRM

Function un.ConfirmShow
  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_STYLE_HEADER_TEXT

  FindWindow $1 "#32770" "" $HWNDPARENT
  SetCtlColors $1 "0F172A" "FFFFFF"

  System::Call "user32::GetDpiForWindow(p r1) i .r2"
  ${If} $2 <= 0
    StrCpy $2 96
  ${EndIf}
  ${If} $(^RTL) = 1
    StrCpy $3 "${__NSD_CheckBox_EXSTYLE} | ${WS_EX_LAYOUTRTL}"
    IntOp $4 50 * $2
  ${Else}
    StrCpy $3 "${__NSD_CheckBox_EXSTYLE}"
    IntOp $4 0 * $2
  ${EndIf}
  IntOp $5 100 * $2
  IntOp $6 400 * $2
  IntOp $7 25 * $2
  IntOp $4 $4 / 96
  IntOp $5 $5 / 96
  IntOp $6 $6 / 96
  IntOp $7 $7 / 96
  System::Call 'user32::CreateWindowEx(i r3, w "${__NSD_CheckBox_CLASS}", w "$(deleteAppData)", i ${__NSD_CheckBox_STYLE}, i r4, i r5, i r6, i r7, p r1, i0, i0, i0) i .s'
  Pop $DeleteAppDataCheckbox
  CreateFont $FontBody "Segoe UI" 9 400
  SendMessage $DeleteAppDataCheckbox ${WM_SETFONT} $FontBody 1
  SetCtlColors $DeleteAppDataCheckbox "0F172A" "FFFFFF"
FunctionEnd

Function un.ConfirmLeave
  SendMessage $DeleteAppDataCheckbox ${BM_GETCHECK} 0 0 $DeleteAppDataCheckboxState
FunctionEnd

!define MUI_PAGE_HEADER_TEXT "Removing ${PRODUCTNAME}"
!define MUI_PAGE_HEADER_SUBTEXT "Cleaning up application files and shortcuts"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.InstFilesShow
!insertmacro MUI_UNPAGE_INSTFILES

Function un.InstFilesShow
  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_STYLE_HEADER_TEXT

  FindWindow $1 "#32770" "" $HWNDPARENT
  ${If} $1 <> 0
    SetCtlColors $1 "0F172A" "FFFFFF"
    CreateFont $FontBody "Segoe UI" 9 400
    GetDlgItem $0 $1 1006
    SendMessage $0 ${WM_SETFONT} $FontBody 1
    SetCtlColors $0 "334155" "FFFFFF"
    GetDlgItem $0 $1 1027
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1016
    ShowWindow $0 ${SW_HIDE}
  ${EndIf}
FunctionEnd

; Languages
{{#each languages}}
!insertmacro MUI_LANGUAGE "{{this}}"
LangString choowHowToInstall 0 ""
{{/each}}
!insertmacro MUI_RESERVEFILE_LANGDLL
{{#each language_files}}
  !include "{{this}}"
{{/each}}

Function .onInit
  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/NS" $NoShortcutMode
  ${IfNot} ${Errors}
    StrCpy $NoShortcutMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}

  ; Default Desktop shortcut checkbox state
  ${If} $NoShortcutMode = 1
  ${OrIf} $UpdateMode = 1
    StrCpy $CreateDesktopShortcutState 0
  ${Else}
    StrCpy $CreateDesktopShortcutState 1
  ${EndIf}

  !if "${STARTMENUFOLDER}" != ""
    StrCpy $AppStartMenuFolder "${STARTMENUFOLDER}"
  !endif

  !if "${DISPLAYLANGUAGESELECTOR}" == "true"
    !insertmacro MUI_LANGDLL_DISPLAY
  !endif

  !insertmacro SetContext

  ${If} $INSTDIR == "${PLACEHOLDER_INSTALL_DIR}"
    !if "${INSTALLMODE}" == "perMachine"
      ${If} ${RunningX64}
        !if "${ARCH}" == "x64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${PRODUCTNAME}"
        !else if "${ARCH}" == "arm64"
          StrCpy $INSTDIR "$PROGRAMFILES64\${PRODUCTNAME}"
        !else
          StrCpy $INSTDIR "$PROGRAMFILES\${PRODUCTNAME}"
        !endif
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\${PRODUCTNAME}"
      ${EndIf}
    !else if "${INSTALLMODE}" == "currentUser"
      StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"
    !endif

    Call RestorePreviousInstallLocation
  ${EndIf}

  ; Detect whether a previous Cadence installation already exists so upgrades run seamlessly
  StrCpy $SeamlessUpgrade 0
  StrCpy $WixMode 0
  Call FindWixInstall
  ${If} $R6 != ""
    StrCpy $WixMode 1
    StrCpy $SeamlessUpgrade 1
  ${Else}
    ReadRegStr $R0 SHCTX "${UNINSTKEY}" "UninstallString"
    ${If} $R0 != ""
      StrCpy $SeamlessUpgrade 1
    ${Else}
      ReadRegStr $R0 HKLM "${UNINSTKEY}" "UninstallString"
      ${If} $R0 != ""
        StrCpy $SeamlessUpgrade 1
      ${EndIf}
    ${EndIf}
  ${EndIf}

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_INIT
  !endif

  ; Abort downgrades if they are disabled, in silent, passive, or update modes
  !if "${ALLOWDOWNGRADES}" == "false"
  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    Call FindWixInstall
    ${If} $R6 != ""
      ReadRegStr $R0 HKLM "$R6" "DisplayVersion"
    ${Else}
      ReadRegStr $R0 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${EndIf}
    nsis_tauri_utils::SemverCompare "${VERSION}" $R0
    Pop $R0
    ${If} $R0 = -1
      ${If} ${Silent}
        System::Call 'kernel32::AttachConsole(i -1)i.r0'
        ${If} $0 <> 0
          System::Call 'kernel32::GetStdHandle(i -11)i.r0'
          System::call 'kernel32::SetConsoleTextAttribute(i r0, i 0x0004)'
          FileWrite $0 "$(silentDowngrades)"
        ${EndIf}
      ${Else}
        MessageBox MB_ICONSTOP "$(silentDowngrades)"
      ${EndIf}
      Abort
    ${EndIf}
  ${EndIf}
  !endif
FunctionEnd

Section WebView2
  ${If} ${RunningX64}
    ReadRegStr $4 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${Else}
    ReadRegStr $4 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${EndIf}
  ${If} $4 == ""
    ReadRegStr $4 HKCU "SOFTWARE\Microsoft\EdgeUpdate\Clients\${WEBVIEW2APPGUID}" "pv"
  ${EndIf}

  ${If} $4 == ""
    ${If} $UpdateMode <> 1
      !if "${INSTALLWEBVIEW2MODE}" == "downloadBootstrapper"
        Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        DetailPrint "$(webview2Downloading)"
        NSISdl::download "https://go.microsoft.com/fwlink/p/?LinkId=2124703" "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Pop $0
        ${If} $0 == "success"
          DetailPrint "$(webview2DownloadSuccess)"
        ${Else}
          DetailPrint "$(webview2DownloadError)"
          Abort "$(webview2AbortError)"
        ${EndIf}
        StrCpy $6 "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Goto install_webview2
      !endif

      !if "${INSTALLWEBVIEW2MODE}" == "embedBootstrapper"
        Delete "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        File "/oname=$TEMP\MicrosoftEdgeWebview2Setup.exe" "${WEBVIEW2BOOTSTRAPPERPATH}"
        DetailPrint "$(installingWebview2)"
        StrCpy $6 "$TEMP\MicrosoftEdgeWebview2Setup.exe"
        Goto install_webview2
      !endif

      !if "${INSTALLWEBVIEW2MODE}" == "offlineInstaller"
        Delete "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe"
        File "/oname=$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe" "${WEBVIEW2INSTALLERPATH}"
        DetailPrint "$(installingWebview2)"
        StrCpy $6 "$TEMP\MicrosoftEdgeWebView2RuntimeInstaller.exe"
        Goto install_webview2
      !endif

      Goto webview2_done

      install_webview2:
        DetailPrint "$(installingWebview2)"
        ExecWait "$6 ${WEBVIEW2INSTALLERARGS} /install" $1
        ${If} $1 = 0
          DetailPrint "$(webview2InstallSuccess)"
        ${Else}
          DetailPrint "$(webview2InstallError)"
          Abort "$(webview2AbortError)"
        ${EndIf}
      webview2_done:
    ${EndIf}
  ${Else}
    !if "${MINIMUMWEBVIEW2VERSION}" != ""
      ${VersionCompare} "${MINIMUMWEBVIEW2VERSION}" "$4" $R0
      ${If} $R0 = 1
        update_webview:
          DetailPrint "$(installingWebview2)"
          ${If} ${RunningX64}
            ReadRegStr $R1 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate" "path"
          ${Else}
            ReadRegStr $R1 HKLM "SOFTWARE\Microsoft\EdgeUpdate" "path"
          ${EndIf}
          ${If} $R1 == ""
            ReadRegStr $R1 HKCU "SOFTWARE\Microsoft\EdgeUpdate" "path"
          ${EndIf}
          ${If} $R1 != ""
            ExecWait `"$R1" /install appguid=${WEBVIEW2APPGUID}&needsadmin=true` $1
            ${If} $1 = 0
              DetailPrint "$(webview2InstallSuccess)"
            ${Else}
              MessageBox MB_ICONEXCLAMATION|MB_ABORTRETRYIGNORE "$(webview2InstallError)" IDIGNORE ignore IDRETRY update_webview
              Quit
              ignore:
            ${EndIf}
          ${EndIf}
      ${EndIf}
    !endif
  ${EndIf}
SectionEnd

Section Install
  SetOutPath $INSTDIR

  !ifmacrodef NSIS_HOOK_PREINSTALL
    !insertmacro NSIS_HOOK_PREINSTALL
  !endif

  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

  ; Copy main executable
  File "${MAINBINARYSRCPATH}"

  ; Copy resources
  {{#each resources_dirs}}
    CreateDirectory "$INSTDIR\\{{this}}"
  {{/each}}
  {{#each resources}}
    File /a "/oname={{this.[1]}}" "{{no-escape @key}}"
  {{/each}}

  ; Copy external binaries
  {{#each binaries}}
    File /a "/oname={{this}}" "{{no-escape @key}}"
  {{/each}}

  ; Create file associations
  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
       !insertmacro APP_ASSOCIATE "{{ext}}" "{{or association.name ext}}" "{{association-description association.description ext}}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0" "Open with ${PRODUCTNAME}" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
    {{/each}}
  {{/each}}

  ; Register deep links
  {{#each deep_link_protocols as |protocol| ~}}
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "URL Protocol" ""
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "" "URL:${BUNDLEID} protocol"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
    WriteRegStr SHCTX "Software\Classes\\{{protocol}}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
  {{/each}}

  ; Create uninstaller
  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Save $INSTDIR in registry for future installations
  WriteRegStr SHCTX "${MANUPRODUCTKEY}" "" $INSTDIR

  !if "${INSTALLMODE}" == "both"
    WriteRegStr SHCTX "${UNINSTKEY}" $MultiUser.InstallMode 1
  !endif

  ; Remove old main binary if it doesn't match new main binary name
  ReadRegStr $OldMainBinaryName SHCTX "${UNINSTKEY}" "MainBinaryName"
  ${If} $OldMainBinaryName != ""
  ${AndIf} $OldMainBinaryName != "${MAINBINARYNAME}.exe"
    Delete "$INSTDIR\$OldMainBinaryName"
  ${EndIf}

  WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"

  ; Registry information for add/remove programs
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayName" "${PRODUCTNAME}"
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayIcon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr SHCTX "${UNINSTKEY}" "Publisher" "${MANUFACTURER}"
  WriteRegStr SHCTX "${UNINSTKEY}" "InstallLocation" "$\"$INSTDIR$\""
  WriteRegStr SHCTX "${UNINSTKEY}" "UninstallString" "$\"$INSTDIR\uninstall.exe$\""
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoModify" "1"
  WriteRegDWORD SHCTX "${UNINSTKEY}" "NoRepair" "1"

  ${GetSize} "$INSTDIR" "/M=uninstall.exe /S=0K /G=0" $0 $1 $2
  IntOp $0 $0 + ${ESTIMATEDSIZE}
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD SHCTX "${UNINSTKEY}" "EstimatedSize" "$0"

  !if "${HOMEPAGE}" != ""
    WriteRegStr SHCTX "${UNINSTKEY}" "URLInfoAbout" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "URLUpdateInfo" "${HOMEPAGE}"
    WriteRegStr SHCTX "${UNINSTKEY}" "HelpLink" "${HOMEPAGE}"
  !endif

  ; Create start menu shortcut
  !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
    Call CreateOrUpdateStartMenuShortcut
  !insertmacro MUI_STARTMENU_WRITE_END

  ; Create desktop shortcut if checked on setup card, or in passive/silent modes
  ${If} $CreateDesktopShortcutState = 1
  ${OrIf} $PassiveMode = 1
  ${OrIf} ${Silent}
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTINSTALL
    !insertmacro NSIS_HOOK_POSTINSTALL
  !endif

  ; Auto-advance smoothly from installation progress straight into the Finish screen
  SetAutoClose true
SectionEnd

Function .onInstSuccess
  ${If} $PassiveMode = 1
  ${OrIf} ${Silent}
    ${GetOptions} $CMDLINE "/R" $R0
    ${IfNot} ${Errors}
      ${GetOptions} $CMDLINE "/ARGS" $R0
      nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" "$R0"
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.onInit
  !insertmacro SetContext

  !if "${INSTALLMODE}" == "both"
    !insertmacro MULTIUSER_UNINIT
  !endif

  !insertmacro MUI_UNGETLANGUAGE

  ${GetOptions} $CMDLINE "/P" $PassiveMode
  ${IfNot} ${Errors}
    StrCpy $PassiveMode 1
  ${EndIf}

  ${GetOptions} $CMDLINE "/UPDATE" $UpdateMode
  ${IfNot} ${Errors}
    StrCpy $UpdateMode 1
  ${EndIf}
FunctionEnd

Section Uninstall
  !ifmacrodef NSIS_HOOK_PREUNINSTALL
    !insertmacro NSIS_HOOK_PREUNINSTALL
  !endif

  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"

  Delete "$INSTDIR\${MAINBINARYNAME}.exe"

  {{#each resources}}
    Delete "$INSTDIR\\{{this.[1]}}"
  {{/each}}

  {{#each binaries}}
    Delete "$INSTDIR\\{{this}}"
  {{/each}}

  {{#each file_associations as |association| ~}}
    {{#each association.ext as |ext| ~}}
      !insertmacro APP_UNASSOCIATE "{{ext}}" "{{or association.name ext}}"
    {{/each}}
  {{/each}}

  {{#each deep_link_protocols as |protocol| ~}}
    ReadRegStr $R7 SHCTX "Software\Classes\\{{protocol}}\shell\open\command" ""
    ${If} $R7 == "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
      DeleteRegKey SHCTX "Software\Classes\\{{protocol}}"
    ${EndIf}
  {{/each}}

  Delete "$INSTDIR\uninstall.exe"

  {{#each resources_ancestors}}
  RMDir /REBOOTOK "$INSTDIR\\{{this}}"
  {{/each}}
  RMDir "$INSTDIR"

  ${If} $UpdateMode <> 1
    !insertmacro DeleteAppUserModelId

    !insertmacro MUI_STARTMENU_GETFOLDER Application $AppStartMenuFolder
    !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
      RMDir "$SMPROGRAMS\$AppStartMenuFolder"
    ${EndIf}
    !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      Delete "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    ${EndIf}

    !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 1
      !insertmacro UnpinShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
      Delete "$DESKTOP\${PRODUCTNAME}.lnk"
    ${EndIf}
  ${EndIf}

  !if "${INSTALLMODE}" == "both"
    DeleteRegKey SHCTX "${UNINSTKEY}"
  !else if "${INSTALLMODE}" == "perMachine"
    DeleteRegKey HKLM "${UNINSTKEY}"
  !else
    DeleteRegKey HKCU "${UNINSTKEY}"
  !endif

  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
  ${EndIf}

  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    DeleteRegKey SHCTX "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty SHCTX "${MANUKEY}"

    DeleteRegValue HKCU "${MANUPRODUCTKEY}" "Installer Language"
    DeleteRegKey /ifempty HKCU "${MANUPRODUCTKEY}"
    DeleteRegKey /ifempty HKCU "${MANUKEY}"

    SetShellVarContext current
    RmDir /r "$APPDATA\${BUNDLEID}"
    RmDir /r "$LOCALAPPDATA\${BUNDLEID}"
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTUNINSTALL
    !insertmacro NSIS_HOOK_POSTUNINSTALL
  !endif

  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    SetAutoClose true
  ${EndIf}
SectionEnd

Function RestorePreviousInstallLocation
  ReadRegStr $4 SHCTX "${MANUPRODUCTKEY}" ""
  StrCmp $4 "" +2 0
    StrCpy $INSTDIR $4
FunctionEnd

Function Skip
  Abort
FunctionEnd

Function SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd

Function un.SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd

Function CreateOrUpdateStartMenuShortcut
  StrCpy $R0 0

  !insertmacro IsShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $0
  ${If} $0 = 1
    !insertmacro SetShortcutTarget "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $R0 1
  ${EndIf}

  !insertmacro IsShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $0
  ${If} $0 = 1
    !insertmacro SetShortcutTarget "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    StrCpy $R0 1
  ${EndIf}

  ${If} $R0 = 1
    Return
  ${EndIf}

  ${If} $WixMode = 0
    ${If} $UpdateMode = 1
    ${OrIf} $NoShortcutMode = 1
      Return
    ${EndIf}
  ${EndIf}

  !if "${STARTMENUFOLDER}" != ""
    CreateDirectory "$SMPROGRAMS\$AppStartMenuFolder"
    CreateShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
  !else
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  !endif
FunctionEnd

Function CreateOrUpdateDesktopShortcut
  !insertmacro IsShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\$OldMainBinaryName"
  Pop $0
  ${If} $0 = 1
    !insertmacro SetShortcutTarget "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    Return
  ${EndIf}

  ${If} $WixMode = 0
    ${If} $UpdateMode = 1
    ${OrIf} $NoShortcutMode = 1
      Return
    ${EndIf}
  ${EndIf}

  CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
FunctionEnd