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

!define /ifndef SS_NOPREFIX 0x00000080

Var PassiveMode
Var UpdateMode
Var NoShortcutMode
Var WixMode
Var SeamlessUpgrade
Var OldMainBinaryName

; Multi-step modern split-panel UI state
Var Dialog
Var IconHandle
Var InstallPathInput
Var BrowseFolderBtn
Var DesktopCheckbox
Var CreateDesktopShortcutState
Var StartMenuCheckbox
Var CreateStartMenuShortcutState
Var DeepLinkCheckbox
Var RegisterDeepLinksState
Var LaunchAppCheckbox
Var LaunchAppCheckboxState
Var FontEyebrow
Var FontDisplay
Var FontSubtitle
Var FontSection
Var FontBody
Var FontMuted
Var FontRailBrand
Var FontRailStep
Var FontBtnPrimary
Var FontBtnSecondary

Name "${PRODUCTNAME}"
Caption "${PRODUCTNAME} Installer"
UninstallCaption "Uninstall ${PRODUCTNAME}"
BrandingText " "
OutFile "${OUTFILE}"

!if "${INSTALLERICON}" != ""
  ReserveFile "${INSTALLERICON}"
!endif
!if "${UNINSTALLERICON}" != ""
  !if "${UNINSTALLERICON}" != "${INSTALLERICON}"
    ReserveFile "${UNINSTALLERICON}"
  !endif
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

; Studio White Canvas & Clean Footer
!define MUI_BGCOLOR "FFFFFF"
!define MUI_HEADER_TRANSPARENT_TEXT
!define MUI_INSTFILESPAGE_PROGRESSBAR "smooth"
ShowInstDetails nevershow
ShowUninstDetails nevershow

; ============================================================================
; Shared Chrome, Typography, DPI & Win32 Split-Panel Helpers
; ============================================================================

!macro __CADENCE_STYLE_CHROME
  ; Windows 11 DWM rounded corners (33), white titlebar (35), slate text (36), subtle border (34)
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 33, *i 2, i 4) i .r0'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 35, *i 0x00FFFFFF, i 4) i .r0'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 36, *i 0x002A170F, i 4) i .r0'
  System::Call 'dwmapi::DwmSetWindowAttribute(p $HWNDPARENT, i 34, *i 0x00F0E8E2, i 4) i .r0'

  ; Hide legacy watermark (1028) & Win95 etched dividers (1035, 1045, 1256)
  GetDlgItem $0 $HWNDPARENT 1028
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1035
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1045
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1256
  ShowWindow $0 ${SW_HIDE}

  ; Apply crisp Segoe UI fonts to action buttons (without SetCtlColors so native button theme remains intact)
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

!macro __CADENCE_INIT_FONTS
  CreateFont $FontEyebrow "Segoe UI" 8 700
  CreateFont $FontDisplay "Segoe UI" 15 600
  CreateFont $FontSubtitle "Segoe UI" 9 400
  CreateFont $FontSection "Segoe UI" 9 600
  CreateFont $FontBody "Segoe UI" 9 400
  CreateFont $FontMuted "Segoe UI" 8 400
  CreateFont $FontRailBrand "Segoe UI" 10 700
  CreateFont $FontRailStep "Segoe UI" 9 600
!macroend

; Computes full edge-to-edge canvas rectangle above the footer action bar into $R7 (width px) and $R8 (height px).
!macro __CADENCE_COMPUTE_CANVAS_RECT
  System::Call "*(i 0, i 0, i 0, i 0) p .r5"
  System::Call "user32::GetClientRect(p $HWNDPARENT, p r5)"
  System::Call "*$5(i, i, i .R7, i .R8)"
  GetDlgItem $0 $HWNDPARENT 1
  ${If} $0 <> 0
    System::Call "user32::GetWindowRect(p r0, p r5)"
    System::Call "user32::ScreenToClient(p $HWNDPARENT, p r5)"
    System::Call "*$5(i, i .r6)"
    System::Call "user32::GetDpiForWindow(p $HWNDPARENT) i .r2"
    ${If} $2 <= 0
      StrCpy $2 96
    ${EndIf}
    IntOp $7 10 * $2
    IntOp $7 $7 / 96
    IntOp $6 $6 - $7
    ${If} $6 > 80
      StrCpy $R8 $6
    ${EndIf}
  ${EndIf}
  System::Free $5
!macroend

!macro __CADENCE_SEND_TO_BACK CTRL_HWND
  System::Call 'user32::SetWindowPos(p ${CTRL_HWND}, p 1, i 0, i 0, i 0, i 0, i 0x0013)'
!macroend

!macro __CADENCE_BRING_TO_FRONT CTRL_HWND
  System::Call 'user32::SetWindowPos(p ${CTRL_HWND}, p 0, i 0, i 0, i 0, i 0, i 0x0013)'
!macroend

!macro __CADENCE_LOAD_HERO_ICON ICON_CTRL ICON_FILE SIZE_DP
  !if "${ICON_FILE}" != ""
    InitPluginsDir
    ${IfNot} ${FileExists} "$PLUGINSDIR\cadence_hero.ico"
      File "/oname=$PLUGINSDIR\cadence_hero.ico" "${ICON_FILE}"
    ${EndIf}
    ${If} $IconHandle <> 0
      System::Call 'user32::DestroyIcon(p $IconHandle)'
      StrCpy $IconHandle 0
    ${EndIf}
    System::Call "user32::GetDpiForWindow(p $HWNDPARENT) i .r2"
    ${If} $2 <= 0
      StrCpy $2 96
    ${EndIf}
    IntOp $3 ${SIZE_DP} * $2
    IntOp $3 $3 / 96
    System::Call 'user32::LoadImageW(p 0, w "$PLUGINSDIR\cadence_hero.ico", i 1, i r3, i r3, i 0x0010) p .r4'
    ${If} $4 <> 0
      StrCpy $IconHandle $4
      SendMessage ${ICON_CTRL} 0x0170 $IconHandle 0
    ${EndIf}
  !endif
!macroend

; Converts DLU rectangle (L, T, W, H) relative to PARENT dialog into pixel ($R1, $R2, $R3, $R4)
!macro __CADENCE_DLU_TO_PX PARENT L T W H
  IntOp $R3 ${L} + ${W}
  IntOp $R4 ${T} + ${H}
  System::Call "*(i ${L}, i ${T}, i R3, i R4) p .R0"
  System::Call "user32::MapDialogRect(p ${PARENT}, p R0)"
  System::Call "*$R0(i .R1, i .R2, i .R3, i .R4)"
  System::Free $R0
  IntOp $R3 $R3 - $R1
  IntOp $R4 $R4 - $R2
!macroend

; Creates a Win32 STATIC control cleanly inside a non-nsDialogs dialog (e.g. MUI_PAGE_INSTFILES / uninstaller)
!macro __CADENCE_WND_STATIC PARENT X Y W H TXT FG BG FONT ZPOS
  System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "${TXT}", i ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|${SS_NOPREFIX}, i ${X}, i ${Y}, i ${W}, i ${H}, p ${PARENT}, p 0, p 0, p 0) p .r9'
  ${If} $9 <> 0
    !if "${FONT}" != ""
      SendMessage $9 ${WM_SETFONT} ${FONT} 1
    !endif
    SetCtlColors $9 "${FG}" "${BG}"
    System::Call 'user32::SetWindowPos(p r9, p ${ZPOS}, i 0, i 0, i 0, i 0, i 0x0013)'
  ${EndIf}
!macroend

; Renders one step row on the dark Obsidian Left Rail inside an nsDialogs page
!macro __CADENCE_NSD_RAIL_STEP STEP_NUM ACTIVE_STEP Y_POS LABEL_TEXT
  !if ${STEP_NUM} < ${ACTIVE_STEP}
    ${NSD_CreateLabel} 16u ${Y_POS}u 10u 11u "✓"
    Pop $0
    SendMessage $0 ${WM_SETFONT} $FontRailStep 1
    SetCtlColors $0 "34D399" "0F172A"
    !insertmacro __CADENCE_BRING_TO_FRONT $0

    ${NSD_CreateLabel} 28u ${Y_POS}u 72u 11u "${LABEL_TEXT}"
    Pop $0
    SendMessage $0 ${WM_SETFONT} $FontBody 1
    SetCtlColors $0 "CBD5E1" "0F172A"
    !insertmacro __CADENCE_BRING_TO_FRONT $0
  !else if ${STEP_NUM} == ${ACTIVE_STEP}
    ${NSD_CreateLabel} 0u ${Y_POS}u 3u 11u ""
    Pop $0
    SetCtlColors $0 "" "3B82F6"
    !insertmacro __CADENCE_BRING_TO_FRONT $0

    ${NSD_CreateLabel} 16u ${Y_POS}u 10u 11u "●"
    Pop $0
    SendMessage $0 ${WM_SETFONT} $FontRailStep 1
    SetCtlColors $0 "3B82F6" "0F172A"
    !insertmacro __CADENCE_BRING_TO_FRONT $0

    ${NSD_CreateLabel} 28u ${Y_POS}u 72u 11u "${LABEL_TEXT}"
    Pop $0
    SendMessage $0 ${WM_SETFONT} $FontRailStep 1
    SetCtlColors $0 "FFFFFF" "0F172A"
    !insertmacro __CADENCE_BRING_TO_FRONT $0
  !else
    ${NSD_CreateLabel} 16u ${Y_POS}u 10u 11u "○"
    Pop $0
    SendMessage $0 ${WM_SETFONT} $FontBody 1
    SetCtlColors $0 "475569" "0F172A"
    !insertmacro __CADENCE_BRING_TO_FRONT $0

    ${NSD_CreateLabel} 28u ${Y_POS}u 72u 11u "${LABEL_TEXT}"
    Pop $0
    SendMessage $0 ${WM_SETFONT} $FontBody 1
    SetCtlColors $0 "64748B" "0F172A"
    !insertmacro __CADENCE_BRING_TO_FRONT $0
  !endif
!macroend

; Renders the full Adobe-style Obsidian Left Stepper Rail on nsDialogs pages (Steps 1, 2, 4)
!macro __CADENCE_NSD_RENDER_RAIL ACTIVE_STEP
  ; Dark obsidian sidebar background spanning 100% canvas height
  ${NSD_CreateLabel} 0u 0u 108u 100% ""
  Pop $1
  SetCtlColors $1 "" "0F172A"

  ; Crisp cobalt edge bar & dark subtle border
  ${NSD_CreateLabel} 0u 0u 3u 100% ""
  Pop $0
  SetCtlColors $0 "" "2563EB"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 107u 0u 1 100% ""
  Pop $0
  SetCtlColors $0 "" "1E293B"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ; App Icon
  nsDialogs::CreateControl STATIC ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|0x00000003|0x00000200 0 16u 16u 28u 28u ""
  Pop $0
  SetCtlColors $0 "" "0F172A"
  !insertmacro __CADENCE_LOAD_HERO_ICON $0 "${INSTALLERICON}" 40
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ; Brand wordmark & version
  ${NSD_CreateLabel} 16u 48u 82u 12u "CADENCE"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontRailBrand 1
  SetCtlColors $0 "FFFFFF" "0F172A"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 16u 60u 82u 10u "Version ${VERSION}"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "94A3B8" "0F172A"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ; Rail divider
  ${NSD_CreateLabel} 16u 75u 74u 1 ""
  Pop $0
  SetCtlColors $0 "" "1E293B"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ; 4-step indicator list
  !insertmacro __CADENCE_NSD_RAIL_STEP 1 ${ACTIVE_STEP} 87 "Welcome"
  !insertmacro __CADENCE_NSD_RAIL_STEP 2 ${ACTIVE_STEP} 107 "Preferences"
  !insertmacro __CADENCE_NSD_RAIL_STEP 3 ${ACTIVE_STEP} 127 "Installing"
  !insertmacro __CADENCE_NSD_RAIL_STEP 4 ${ACTIVE_STEP} 147 "Ready"

  ; Bottom rail status badge
  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 16u 174u 82u 11u "Seamless upgrade"
    Pop $0
    SetCtlColors $0 "38BDF8" "0F172A"
  ${Else}
    ${NSD_CreateLabel} 16u 174u 82u 11u "Desktop Setup"
    Pop $0
    SetCtlColors $0 "64748B" "0F172A"
  ${EndIf}
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ; Send rail base panel behind all rail elements
  !insertmacro __CADENCE_SEND_TO_BACK $1

  ; Edge-to-edge bottom hairline directly above button strip
  ${NSD_CreateLabel} 0u 0u 100% 1 ""
  Pop $0
  SetCtlColors $0 "" "E2E8F0"
  IntOp $2 $R8 - 1
  System::Call 'user32::SetWindowPos(p r0, p 0, i 0, i r2, i $R7, i 1, i 0x0010)'
!macroend

; Renders one step row on the dark Obsidian Left Rail inside a Win32 #32770 page (Step 3 & Uninstaller)
!macro __CADENCE_WND_RAIL_STEP PARENT STEP_NUM ACTIVE_STEP Y_POS LABEL_TEXT
  !if ${STEP_NUM} < ${ACTIVE_STEP}
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 16 ${Y_POS} 10 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "✓" "34D399" "0F172A" $FontRailStep 0
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 28 ${Y_POS} 72 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "${LABEL_TEXT}" "CBD5E1" "0F172A" $FontBody 0
  !else if ${STEP_NUM} == ${ACTIVE_STEP}
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 0 ${Y_POS} 3 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "" "" "3B82F6" "" 0
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 16 ${Y_POS} 10 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "●" "3B82F6" "0F172A" $FontRailStep 0
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 28 ${Y_POS} 72 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "${LABEL_TEXT}" "FFFFFF" "0F172A" $FontRailStep 0
  !else
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 16 ${Y_POS} 10 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "○" "475569" "0F172A" $FontBody 0
    !insertmacro __CADENCE_DLU_TO_PX ${PARENT} 28 ${Y_POS} 72 11
    !insertmacro __CADENCE_WND_STATIC ${PARENT} $R1 $R2 $R3 $R4 "${LABEL_TEXT}" "64748B" "0F172A" $FontBody 0
  !endif
!macroend

; Creates a crisp #F8FAFC card tile with cobalt/emerald accent strip in nsDialogs
!macro __CADENCE_NSD_FEATURE_CARD Y_POS ACCENT_HEX TITLE_TXT DESC_TXT
  !define /math __CARD_T ${Y_POS} + 5
  !define /math __CARD_D ${Y_POS} + 16

  ${NSD_CreateLabel} 124u ${Y_POS}u 190u 28u ""
  Pop $R5
  SetCtlColors $R5 "" "F8FAFC"

  ${NSD_CreateLabel} 124u ${Y_POS}u 2u 28u ""
  Pop $0
  SetCtlColors $0 "" "${ACCENT_HEX}"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 133u ${__CARD_T}u 176u 10u "${TITLE_TXT}"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSection 1
  SetCtlColors $0 "0F172A" "F8FAFC"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 133u ${__CARD_D}u 176u 10u "${DESC_TXT}"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "64748B" "F8FAFC"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  !insertmacro __CADENCE_SEND_TO_BACK $R5
  !undef __CARD_T
  !undef __CARD_D
!macroend

; ============================================================================
; Installer Pages (4-Step Enterprise Flow: Welcome -> Preferences -> Install -> Ready)
; ============================================================================

; STEP 1: Welcome & Overview
Page custom StepWelcomeShow

Function StepWelcomeShow
  ${If} $PassiveMode = 1
  ${OrIf} $UpdateMode = 1
    Abort
  ${EndIf}

  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS
  !insertmacro __CADENCE_COMPUTE_CANVAS_RECT

  ; Hide Back; label primary CTA "Continue"
  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 2
  ShowWindow $0 ${SW_SHOW}
  GetDlgItem $0 $HWNDPARENT 1
  SendMessage $0 ${WM_SETTEXT} 0 "STR:Continue"

  GetDlgItem $0 $HWNDPARENT 1044
  System::Call 'user32::SetWindowPos(p r0, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'

  nsDialogs::Create 1044
  Pop $Dialog
  ${If} $Dialog == error
    Abort
  ${EndIf}
  System::Call 'user32::SetWindowPos(p $Dialog, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'
  SetCtlColors $Dialog "0F172A" "FFFFFF"

  !insertmacro __CADENCE_NSD_RENDER_RAIL 1

  ; Right Workspace Canvas
  ${NSD_CreateLabel} 124u 18u 190u 10u "STEP 1 OF 4  ·  WELCOME"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontEyebrow 1
  SetCtlColors $0 "2563EB" "FFFFFF"

  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 124u 30u 190u 18u "Update ${PRODUCTNAME} to v${VERSION}"
  ${Else}
    ${NSD_CreateLabel} 124u 30u 190u 18u "Welcome to ${PRODUCTNAME}"
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontDisplay 1
  SetCtlColors $0 "0F172A" "FFFFFF"

  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 124u 50u 190u 22u "An earlier installation was detected. All workspaces, team schedules, and signed-in sessions stay intact."
  ${Else}
    ${NSD_CreateLabel} 124u 50u 190u 22u "Set up the native Cadence desktop workspace for hospital teams in a few guided steps."
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "475569" "FFFFFF"

  !insertmacro __CADENCE_NSD_FEATURE_CARD 78 "2563EB" "Real-Time Shift Workspace" "Live schedules, roster updates, and team coordination"
  !insertmacro __CADENCE_NSD_FEATURE_CARD 111 "0EA5E9" "Fairness & Audit Clarity" "Balanced workload tracking with clear reporting history"
  !insertmacro __CADENCE_NSD_FEATURE_CARD 144 "059669" "Seamless Desktop Updates" "Verified WebView2 runtime and cadence:// deep-link support"

  nsDialogs::Show
FunctionEnd

; STEP 2: Install Location & Preferences
Page custom StepOptionsShow StepOptionsLeave

Function StepOptionsShow
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}

  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS
  !insertmacro __CADENCE_COMPUTE_CANVAS_RECT

  ; Show Back (unless /UPDATE skipped Step 1); set CTA to Install / Update Now
  GetDlgItem $0 $HWNDPARENT 3
  ${If} $UpdateMode = 1
    ShowWindow $0 ${SW_HIDE}
  ${Else}
    ShowWindow $0 ${SW_SHOW}
    SendMessage $0 ${WM_SETTEXT} 0 "STR:Back"
  ${EndIf}
  GetDlgItem $0 $HWNDPARENT 2
  ShowWindow $0 ${SW_SHOW}
  GetDlgItem $0 $HWNDPARENT 1
  ${If} $SeamlessUpgrade = 1
    SendMessage $0 ${WM_SETTEXT} 0 "STR:&Update Now"
  ${Else}
    SendMessage $0 ${WM_SETTEXT} 0 "STR:&Install"
  ${EndIf}

  GetDlgItem $0 $HWNDPARENT 1044
  System::Call 'user32::SetWindowPos(p r0, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'

  nsDialogs::Create 1044
  Pop $Dialog
  ${If} $Dialog == error
    Abort
  ${EndIf}
  System::Call 'user32::SetWindowPos(p $Dialog, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'
  SetCtlColors $Dialog "0F172A" "FFFFFF"

  !insertmacro __CADENCE_NSD_RENDER_RAIL 2

  ${NSD_CreateLabel} 124u 18u 190u 10u "STEP 2 OF 4  ·  PREFERENCES"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontEyebrow 1
  SetCtlColors $0 "2563EB" "FFFFFF"

  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 124u 30u 190u 18u "Confirm update settings"
  ${Else}
    ${NSD_CreateLabel} 124u 30u 190u 18u "Customize installation"
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontDisplay 1
  SetCtlColors $0 "0F172A" "FFFFFF"

  ; Install Location
  ${NSD_CreateLabel} 124u 52u 190u 11u "Install location"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSection 1
  SetCtlColors $0 "1E293B" "FFFFFF"

  ${NSD_CreateText} 124u 65u 134u 15u "$INSTDIR"
  Pop $InstallPathInput
  SendMessage $InstallPathInput ${WM_SETFONT} $FontBody 1
  SetCtlColors $InstallPathInput "0F172A" "F8FAFC"
  ${NSD_OnChange} $InstallPathInput OnInstallPathChanged

  ${NSD_CreateButton} 262u 65u 52u 15u "Browse..."
  Pop $BrowseFolderBtn
  SendMessage $BrowseFolderBtn ${WM_SETFONT} $FontBody 1
  ${NSD_OnClick} $BrowseFolderBtn OnBrowseInstallDir

  ${If} $SeamlessUpgrade = 1
    SendMessage $InstallPathInput ${EM_SETREADONLY} 1 0
    EnableWindow $BrowseFolderBtn 0
    ${NSD_CreateLabel} 124u 83u 190u 10u "Existing installation folder is locked for seamless update."
    Pop $0
    SetCtlColors $0 "2563EB" "FFFFFF"
  ${Else}
    !if "${INSTALLMODE}" == "perMachine"
      ${NSD_CreateLabel} 124u 83u 190u 10u "System-wide installation for all users on this PC"
    !else
      ${NSD_CreateLabel} 124u 83u 190u 10u "Per-user installation  ·  No administrator prompt needed"
    !endif
    Pop $0
    SetCtlColors $0 "64748B" "FFFFFF"
  ${EndIf}
  SendMessage $0 ${WM_SETFONT} $FontMuted 1

  ; Subtle horizontal divider
  ${NSD_CreateLabel} 124u 97u 190u 1 ""
  Pop $0
  SetCtlColors $0 "" "E2E8F0"

  ; Integration options
  ${NSD_CreateLabel} 124u 105u 190u 11u "Desktop & integration"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontSection 1
  SetCtlColors $0 "1E293B" "FFFFFF"

  ${NSD_CreateCheckbox} 124u 119u 188u 14u "$(createDesktop)"
  Pop $DesktopCheckbox
  SendMessage $DesktopCheckbox ${WM_SETFONT} $FontBody 1
  SetCtlColors $DesktopCheckbox "0F172A" "FFFFFF"
  ${If} $CreateDesktopShortcutState = 1
    ${NSD_Check} $DesktopCheckbox
  ${EndIf}
  ${NSD_OnClick} $DesktopCheckbox OnToggleDesktopShortcut
  ${If} $NoShortcutMode = 1
  ${OrIf} $UpdateMode = 1
    EnableWindow $DesktopCheckbox 0
  ${EndIf}

  ${NSD_CreateCheckbox} 124u 135u 188u 14u "Add ${PRODUCTNAME} to Start Menu"
  Pop $StartMenuCheckbox
  SendMessage $StartMenuCheckbox ${WM_SETFONT} $FontBody 1
  SetCtlColors $StartMenuCheckbox "0F172A" "FFFFFF"
  ${If} $CreateStartMenuShortcutState = 1
    ${NSD_Check} $StartMenuCheckbox
  ${EndIf}
  ${NSD_OnClick} $StartMenuCheckbox OnToggleStartMenuShortcut
  ${If} $NoShortcutMode = 1
  ${OrIf} $UpdateMode = 1
    EnableWindow $StartMenuCheckbox 0
  ${EndIf}

  ${NSD_CreateCheckbox} 124u 151u 188u 14u "Register cadence:// desktop links"
  Pop $DeepLinkCheckbox
  SendMessage $DeepLinkCheckbox ${WM_SETFONT} $FontBody 1
  SetCtlColors $DeepLinkCheckbox "0F172A" "FFFFFF"
  ${If} $RegisterDeepLinksState = 1
    ${NSD_Check} $DeepLinkCheckbox
  ${EndIf}
  ${NSD_OnClick} $DeepLinkCheckbox OnToggleDeepLinks

  ${NSD_CreateLabel} 124u 171u 190u 12u "Includes automatic WebView2 runtime check during setup."
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "64748B" "FFFFFF"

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
    StrCpy $INSTDIR "$0"
  ${EndIf}
FunctionEnd

Function OnInstallPathChanged
  Pop $0
  ${If} $SeamlessUpgrade <> 1
    ${NSD_GetText} $InstallPathInput $1
    ${If} $1 != ""
      StrCpy $INSTDIR "$1"
    ${EndIf}
  ${EndIf}
FunctionEnd

Function OnToggleDesktopShortcut
  Pop $0
  ${NSD_GetState} $DesktopCheckbox $CreateDesktopShortcutState
FunctionEnd

Function OnToggleStartMenuShortcut
  Pop $0
  ${NSD_GetState} $StartMenuCheckbox $CreateStartMenuShortcutState
FunctionEnd

Function OnToggleDeepLinks
  Pop $0
  ${NSD_GetState} $DeepLinkCheckbox $RegisterDeepLinksState
FunctionEnd

Function StepOptionsLeave
  ${If} $SeamlessUpgrade <> 1
    ${NSD_GetText} $InstallPathInput $0
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${EndIf}
  ${EndIf}
  ${NSD_GetState} $DesktopCheckbox $CreateDesktopShortcutState
  ${NSD_GetState} $StartMenuCheckbox $CreateStartMenuShortcutState
  ${NSD_GetState} $DeepLinkCheckbox $RegisterDeepLinksState
FunctionEnd

; Optional License & InstallMode pages (preserved for template completeness)
!define __NEED_SKIP_IF_PASSIVE 0
!if "${LICENSE}" != ""
  !undef __NEED_SKIP_IF_PASSIVE
  !define __NEED_SKIP_IF_PASSIVE 1
  !define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfPassive
  !insertmacro MUI_PAGE_LICENSE "${LICENSE}"
!endif

!if "${INSTALLMODE}" == "both"
  !undef __NEED_SKIP_IF_PASSIVE
  !define __NEED_SKIP_IF_PASSIVE 1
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

; Hidden Start Menu macro registration (provides $AppStartMenuFolder for MUI_STARTMENU_WRITE_* / GETFOLDER)
Var AppStartMenuFolder
!define MUI_PAGE_CUSTOMFUNCTION_PRE Skip
!if "${STARTMENUFOLDER}" != ""
  !define MUI_STARTMENUPAGE_DEFAULTFOLDER "${STARTMENUFOLDER}"
!endif
!insertmacro MUI_PAGE_STARTMENU Application $AppStartMenuFolder

; STEP 3: Split-Panel Progress Screen (matches Left Obsidian Stepper Rail seamlessly)
!define MUI_PAGE_CUSTOMFUNCTION_SHOW InstFilesShow
!insertmacro MUI_PAGE_INSTFILES

Function InstFilesShow
  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS
  !insertmacro __CADENCE_COMPUTE_CANVAS_RECT

  ; Hide Back on active installation
  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}

  FindWindow $1 "#32770" "" $HWNDPARENT
  ${If} $1 <> 0
    System::Call 'user32::SetWindowPos(p r1, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'
    SetCtlColors $1 "0F172A" "FFFFFF"

    ; Hide "Show details" button & raw extraction list view
    GetDlgItem $0 $1 1027
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1016
    ShowWindow $0 ${SW_HIDE}

    ; Obsidian Left Rail spanning full canvas height
    !insertmacro __CADENCE_DLU_TO_PX $1 0 0 108 10
    !insertmacro __CADENCE_WND_STATIC $1 0 0 $R3 $R8 "" "" "0F172A" "" 1

    !insertmacro __CADENCE_DLU_TO_PX $1 0 0 3 10
    !insertmacro __CADENCE_WND_STATIC $1 0 0 $R3 $R8 "" "" "2563EB" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 107 0 1 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 0 1 $R8 "" "" "1E293B" "" 0

    ; App Icon inside Rail
    !insertmacro __CADENCE_DLU_TO_PX $1 16 16 28 28
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|0x00000003|0x00000200, i $R1, i $R2, i $R3, i $R4, p $1, p 0, p 0, p 0) p .r9'
    ${If} $9 <> 0
      SetCtlColors $9 "" "0F172A"
      !insertmacro __CADENCE_LOAD_HERO_ICON $9 "${INSTALLERICON}" 40
      !insertmacro __CADENCE_BRING_TO_FRONT $9
    ${EndIf}

    !insertmacro __CADENCE_DLU_TO_PX $1 16 48 82 12
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "CADENCE" "FFFFFF" "0F172A" $FontRailBrand 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 60 82 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Version ${VERSION}" "94A3B8" "0F172A" $FontMuted 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 75 74 1
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 1 "" "" "1E293B" "" 0

    !insertmacro __CADENCE_WND_RAIL_STEP $1 1 3 87 "Welcome"
    !insertmacro __CADENCE_WND_RAIL_STEP $1 2 3 107 "Preferences"
    !insertmacro __CADENCE_WND_RAIL_STEP $1 3 3 127 "Installing"
    !insertmacro __CADENCE_WND_RAIL_STEP $1 4 3 147 "Ready"

    !insertmacro __CADENCE_DLU_TO_PX $1 16 174 82 11
    ${If} $SeamlessUpgrade = 1
      !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Seamless upgrade" "38BDF8" "0F172A" $FontMuted 0
    ${Else}
      !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Desktop Setup" "64748B" "0F172A" $FontMuted 0
    ${EndIf}

    ; Right Canvas Content
    !insertmacro __CADENCE_DLU_TO_PX $1 124 18 190 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "STEP 3 OF 4  ·  INSTALLING" "2563EB" "FFFFFF" $FontEyebrow 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 30 190 18
    ${If} $SeamlessUpgrade = 1
      !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Updating ${PRODUCTNAME}..." "0F172A" "FFFFFF" $FontDisplay 0
    ${Else}
      !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Installing ${PRODUCTNAME}..." "0F172A" "FFFFFF" $FontDisplay 0
    ${EndIf}

    !insertmacro __CADENCE_DLU_TO_PX $1 124 50 190 22
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Extracting application files, checking WebView2 runtime compatibility, and applying your preferences." "475569" "FFFFFF" $FontBody 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 76 190 1
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 1 "" "" "E2E8F0" "" 0

    ; Reposition live status label (1006) cleanly onto the white right canvas
    !insertmacro __CADENCE_DLU_TO_PX $1 124 90 190 13
    GetDlgItem $0 $1 1006
    ${If} $0 <> 0
      SendMessage $0 ${WM_SETFONT} $FontSection 1
      SetCtlColors $0 "1E293B" "FFFFFF"
      System::Call 'user32::SetWindowPos(p r0, p 0, i $R1, i $R2, i $R3, i $R4, i 0x0010)'
    ${EndIf}

    ; Reposition smooth progress bar (1004) cleanly below status label
    !insertmacro __CADENCE_DLU_TO_PX $1 124 106 190 11
    GetDlgItem $0 $1 1004
    ${If} $0 <> 0
      System::Call 'user32::SetWindowPos(p r0, p 0, i $R1, i $R2, i $R3, i $R4, i 0x0010)'
    ${EndIf}

    ; Target folder summary card
    !insertmacro __CADENCE_DLU_TO_PX $1 124 130 190 42
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "" "" "F8FAFC" "" 1

    !insertmacro __CADENCE_DLU_TO_PX $1 124 130 2 42
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "" "" "2563EB" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 133 136 176 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "TARGET LOCATION" "64748B" "F8FAFC" $FontEyebrow 0

    !insertmacro __CADENCE_DLU_TO_PX $1 133 148 176 20
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "$INSTDIR" "0F172A" "F8FAFC" $FontBody 0

    ; Bottom hairline divider
    IntOp $2 $R8 - 1
    !insertmacro __CADENCE_WND_STATIC $1 0 $2 $R7 1 "" "" "E2E8F0" "" 0
  ${EndIf}
FunctionEnd

; STEP 4: Ready & Launch Screen
Page custom StepFinishShow StepFinishLeave

Function StepFinishShow
  ${If} $PassiveMode = 1
    Abort
  ${EndIf}

  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS
  !insertmacro __CADENCE_COMPUTE_CANVAS_RECT

  ; Hide Back & Cancel; set Finish primary CTA
  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 2
  ShowWindow $0 ${SW_HIDE}
  GetDlgItem $0 $HWNDPARENT 1
  SendMessage $0 ${WM_SETTEXT} 0 "STR:&Finish"

  GetDlgItem $0 $HWNDPARENT 1044
  System::Call 'user32::SetWindowPos(p r0, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'

  nsDialogs::Create 1044
  Pop $Dialog
  ${If} $Dialog == error
    Abort
  ${EndIf}
  System::Call 'user32::SetWindowPos(p $Dialog, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'
  SetCtlColors $Dialog "0F172A" "FFFFFF"

  !insertmacro __CADENCE_NSD_RENDER_RAIL 4

  ${NSD_CreateLabel} 124u 18u 190u 10u "STEP 4 OF 4  ·  SETUP COMPLETE"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontEyebrow 1
  SetCtlColors $0 "059669" "FFFFFF"

  ${If} $SeamlessUpgrade = 1
    ${NSD_CreateLabel} 124u 30u 190u 18u "${PRODUCTNAME} updated to v${VERSION}"
  ${Else}
    ${NSD_CreateLabel} 124u 30u 190u 18u "${PRODUCTNAME} is ready"
  ${EndIf}
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontDisplay 1
  SetCtlColors $0 "0F172A" "FFFFFF"

  ${NSD_CreateLabel} 124u 50u 190u 22u "Installation finished cleanly. All desktop integrations are ready and future updates preserve your local data."
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "475569" "FFFFFF"

  ; Summary card with emerald completion accent
  ${NSD_CreateLabel} 124u 78u 190u 54u ""
  Pop $R5
  SetCtlColors $R5 "" "F8FAFC"

  ${NSD_CreateLabel} 124u 78u 2u 54u ""
  Pop $0
  SetCtlColors $0 "" "059669"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 133u 84u 176u 10u "INSTALLED DIRECTORY"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontEyebrow 1
  SetCtlColors $0 "64748B" "F8FAFC"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 133u 96u 176u 18u "$INSTDIR"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontBody 1
  SetCtlColors $0 "0F172A" "F8FAFC"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  ${NSD_CreateLabel} 133u 116u 176u 10u "Version ${VERSION}  ·  Verified & ready to launch"
  Pop $0
  SendMessage $0 ${WM_SETFONT} $FontMuted 1
  SetCtlColors $0 "059669" "F8FAFC"
  !insertmacro __CADENCE_BRING_TO_FRONT $0

  !insertmacro __CADENCE_SEND_TO_BACK $R5

  ${NSD_CreateCheckbox} 124u 144u 188u 14u "Launch ${PRODUCTNAME} now"
  Pop $LaunchAppCheckbox
  SendMessage $LaunchAppCheckbox ${WM_SETFONT} $FontSection 1
  SetCtlColors $LaunchAppCheckbox "0F172A" "FFFFFF"
  ${NSD_Check} $LaunchAppCheckbox

  nsDialogs::Show
FunctionEnd

Function StepFinishLeave
  ${NSD_GetState} $LaunchAppCheckbox $LaunchAppCheckboxState
  ${If} $LaunchAppCheckboxState = ${BST_CHECKED}
    Call RunMainBinary
  ${EndIf}
FunctionEnd

Function RunMainBinary
  nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
FunctionEnd

; ============================================================================
; Uninstaller Pages (2-Step Split-Panel Obsidian + White Flow)
; ============================================================================
Var DeleteAppDataCheckbox
Var DeleteAppDataCheckboxState
!define /ifndef WS_EX_LAYOUTRTL 0x00400000

!define MUI_PAGE_CUSTOMFUNCTION_PRE un.SkipIfPassive
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE un.ConfirmLeave
!insertmacro MUI_UNPAGE_CONFIRM

Function un.ConfirmShow
  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS
  !insertmacro __CADENCE_COMPUTE_CANVAS_RECT

  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}

  FindWindow $1 "#32770" "" $HWNDPARENT
  ${If} $1 <> 0
    System::Call 'user32::SetWindowPos(p r1, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'
    SetCtlColors $1 "0F172A" "FFFFFF"

    ; Hide built-in Confirm intro & directory label controls if present (1000, 1001, 1002, 1006)
    GetDlgItem $0 $1 1006
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1000
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1001
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1002
    ShowWindow $0 ${SW_HIDE}

    ; Left Obsidian Rail (Step 1 active)
    !insertmacro __CADENCE_DLU_TO_PX $1 0 0 108 10
    !insertmacro __CADENCE_WND_STATIC $1 0 0 $R3 $R8 "" "" "0F172A" "" 1

    !insertmacro __CADENCE_DLU_TO_PX $1 0 0 3 10
    !insertmacro __CADENCE_WND_STATIC $1 0 0 $R3 $R8 "" "" "2563EB" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 107 0 1 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 0 1 $R8 "" "" "1E293B" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 16 28 28
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|0x00000003|0x00000200, i $R1, i $R2, i $R3, i $R4, p $1, p 0, p 0, p 0) p .r9'
    ${If} $9 <> 0
      SetCtlColors $9 "" "0F172A"
      !if "${UNINSTALLERICON}" != ""
        !insertmacro __CADENCE_LOAD_HERO_ICON $9 "${UNINSTALLERICON}" 40
      !else
        !insertmacro __CADENCE_LOAD_HERO_ICON $9 "${INSTALLERICON}" 40
      !endif
      !insertmacro __CADENCE_BRING_TO_FRONT $9
    ${EndIf}

    !insertmacro __CADENCE_DLU_TO_PX $1 16 48 82 12
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "CADENCE" "FFFFFF" "0F172A" $FontRailBrand 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 60 82 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Uninstaller" "94A3B8" "0F172A" $FontMuted 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 75 74 1
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 1 "" "" "1E293B" "" 0

    !insertmacro __CADENCE_WND_RAIL_STEP $1 1 1 87 "Confirm"
    !insertmacro __CADENCE_WND_RAIL_STEP $1 2 1 107 "Removing"

    ; Right Canvas Content
    !insertmacro __CADENCE_DLU_TO_PX $1 124 18 190 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "UNINSTALL  ·  STEP 1 OF 2" "2563EB" "FFFFFF" $FontEyebrow 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 30 190 18
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Uninstall ${PRODUCTNAME}" "0F172A" "FFFFFF" $FontDisplay 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 50 190 22
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "This removes the desktop binary, Start Menu shortcuts, and cadence:// protocol links from this computer." "475569" "FFFFFF" $FontBody 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 80 190 42
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "" "" "F8FAFC" "" 1

    !insertmacro __CADENCE_DLU_TO_PX $1 124 80 2 42
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "" "" "2563EB" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 133 86 176 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "INSTALL LOCATION" "64748B" "F8FAFC" $FontEyebrow 0

    !insertmacro __CADENCE_DLU_TO_PX $1 133 98 176 20
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "$INSTDIR" "0F172A" "F8FAFC" $FontBody 0

    ; Reposition or create Delete AppData checkbox cleanly on the white right canvas
    !insertmacro __CADENCE_DLU_TO_PX $1 124 134 188 16
    ${If} $(^RTL) = 1
      IntOp $3 ${__NSD_CheckBox_EXSTYLE} | ${WS_EX_LAYOUTRTL}
    ${Else}
      StrCpy $3 "${__NSD_CheckBox_EXSTYLE}"
    ${EndIf}
    System::Call 'user32::CreateWindowExW(i r3, w "${__NSD_CheckBox_CLASS}", w "$(deleteAppData)", i ${__NSD_CheckBox_STYLE}, i $R1, i $R2, i $R3, i $R4, p r1, p 0, p 0, p 0) p .s'
    Pop $DeleteAppDataCheckbox
    SendMessage $DeleteAppDataCheckbox ${WM_SETFONT} $FontBody 1
    SetCtlColors $DeleteAppDataCheckbox "0F172A" "FFFFFF"
    !insertmacro __CADENCE_BRING_TO_FRONT $DeleteAppDataCheckbox

    IntOp $2 $R8 - 1
    !insertmacro __CADENCE_WND_STATIC $1 0 $2 $R7 1 "" "" "E2E8F0" "" 0
  ${EndIf}
FunctionEnd

Function un.ConfirmLeave
  SendMessage $DeleteAppDataCheckbox ${BM_GETCHECK} 0 0 $DeleteAppDataCheckboxState
FunctionEnd

!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.InstFilesShow
!insertmacro MUI_UNPAGE_INSTFILES

Function un.InstFilesShow
  !insertmacro __CADENCE_STYLE_CHROME
  !insertmacro __CADENCE_HIDE_STANDARD_HEADER
  !insertmacro __CADENCE_INIT_FONTS
  !insertmacro __CADENCE_COMPUTE_CANVAS_RECT

  GetDlgItem $0 $HWNDPARENT 3
  ShowWindow $0 ${SW_HIDE}

  FindWindow $1 "#32770" "" $HWNDPARENT
  ${If} $1 <> 0
    System::Call 'user32::SetWindowPos(p r1, p 0, i 0, i 0, i $R7, i $R8, i 0x0014)'
    SetCtlColors $1 "0F172A" "FFFFFF"

    GetDlgItem $0 $1 1027
    ShowWindow $0 ${SW_HIDE}
    GetDlgItem $0 $1 1016
    ShowWindow $0 ${SW_HIDE}

    ; Left Obsidian Rail (Step 2 active)
    !insertmacro __CADENCE_DLU_TO_PX $1 0 0 108 10
    !insertmacro __CADENCE_WND_STATIC $1 0 0 $R3 $R8 "" "" "0F172A" "" 1

    !insertmacro __CADENCE_DLU_TO_PX $1 0 0 3 10
    !insertmacro __CADENCE_WND_STATIC $1 0 0 $R3 $R8 "" "" "2563EB" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 107 0 1 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 0 1 $R8 "" "" "1E293B" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 16 28 28
    System::Call 'user32::CreateWindowExW(i 0, w "STATIC", w "", i ${WS_CHILD}|${WS_VISIBLE}|${WS_CLIPSIBLINGS}|0x00000003|0x00000200, i $R1, i $R2, i $R3, i $R4, p $1, p 0, p 0, p 0) p .r9'
    ${If} $9 <> 0
      SetCtlColors $9 "" "0F172A"
      !if "${UNINSTALLERICON}" != ""
        !insertmacro __CADENCE_LOAD_HERO_ICON $9 "${UNINSTALLERICON}" 40
      !else
        !insertmacro __CADENCE_LOAD_HERO_ICON $9 "${INSTALLERICON}" 40
      !endif
      !insertmacro __CADENCE_BRING_TO_FRONT $9
    ${EndIf}

    !insertmacro __CADENCE_DLU_TO_PX $1 16 48 82 12
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "CADENCE" "FFFFFF" "0F172A" $FontRailBrand 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 60 82 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Uninstaller" "94A3B8" "0F172A" $FontMuted 0

    !insertmacro __CADENCE_DLU_TO_PX $1 16 75 74 1
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 1 "" "" "1E293B" "" 0

    !insertmacro __CADENCE_WND_RAIL_STEP $1 1 2 87 "Confirm"
    !insertmacro __CADENCE_WND_RAIL_STEP $1 2 2 107 "Removing"

    ; Right Canvas Content
    !insertmacro __CADENCE_DLU_TO_PX $1 124 18 190 10
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "UNINSTALL  ·  STEP 2 OF 2" "2563EB" "FFFFFF" $FontEyebrow 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 30 190 18
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Removing ${PRODUCTNAME}..." "0F172A" "FFFFFF" $FontDisplay 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 50 190 22
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 $R4 "Cleaning up application files, shortcuts, and registry entries." "475569" "FFFFFF" $FontBody 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 76 190 1
    !insertmacro __CADENCE_WND_STATIC $1 $R1 $R2 $R3 1 "" "" "E2E8F0" "" 0

    !insertmacro __CADENCE_DLU_TO_PX $1 124 90 190 13
    GetDlgItem $0 $1 1006
    ${If} $0 <> 0
      SendMessage $0 ${WM_SETFONT} $FontSection 1
      SetCtlColors $0 "1E293B" "FFFFFF"
      System::Call 'user32::SetWindowPos(p r0, p 0, i $R1, i $R2, i $R3, i $R4, i 0x0010)'
    ${EndIf}

    !insertmacro __CADENCE_DLU_TO_PX $1 124 106 190 11
    GetDlgItem $0 $1 1004
    ${If} $0 <> 0
      System::Call 'user32::SetWindowPos(p r0, p 0, i $R1, i $R2, i $R3, i $R4, i 0x0010)'
    ${EndIf}

    IntOp $2 $R8 - 1
    !insertmacro __CADENCE_WND_STATIC $1 0 $2 $R7 1 "" "" "E2E8F0" "" 0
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

  ; Default integration preferences
  ${If} $NoShortcutMode = 1
  ${OrIf} $UpdateMode = 1
    StrCpy $CreateDesktopShortcutState 0
    StrCpy $CreateStartMenuShortcutState 0
  ${Else}
    StrCpy $CreateDesktopShortcutState 1
    StrCpy $CreateStartMenuShortcutState 1
  ${EndIf}
  StrCpy $RegisterDeepLinksState 1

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

  ; Register deep links (respects Step 2 toggle, always active in passive/silent modes)
  ${If} $RegisterDeepLinksState = 1
  ${OrIf} $PassiveMode = 1
  ${OrIf} ${Silent}
    {{#each deep_link_protocols as |protocol| ~}}
      WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "URL Protocol" ""
      WriteRegStr SHCTX "Software\Classes\\{{protocol}}" "" "URL:${BUNDLEID} protocol"
      WriteRegStr SHCTX "Software\Classes\\{{protocol}}\DefaultIcon" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\",0"
      WriteRegStr SHCTX "Software\Classes\\{{protocol}}\shell\open\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""
    {{/each}}
  ${EndIf}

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

  ; Create start menu shortcut if checked in Step 2, or in passive/silent modes
  ${If} $CreateStartMenuShortcutState = 1
  ${OrIf} $PassiveMode = 1
  ${OrIf} ${Silent}
    !insertmacro MUI_STARTMENU_WRITE_BEGIN Application
      Call CreateOrUpdateStartMenuShortcut
    !insertmacro MUI_STARTMENU_WRITE_END
  ${EndIf}

  ; Create desktop shortcut if checked in Step 2, or in passive/silent modes
  ${If} $CreateDesktopShortcutState = 1
  ${OrIf} $PassiveMode = 1
  ${OrIf} ${Silent}
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}

  !ifmacrodef NSIS_HOOK_POSTINSTALL
    !insertmacro NSIS_HOOK_POSTINSTALL
  !endif

  ; Auto-advance smoothly from Step 3 Installing straight into Step 4 Ready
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

!if ${__NEED_SKIP_IF_PASSIVE} = 1
Function SkipIfPassive
  ${IfThen} $PassiveMode = 1  ${|} Abort ${|}
FunctionEnd
!endif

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
  !insertmacro SetLnkAppUserModelId "$DESKTOP\${MAINBINARYNAME}.lnk"
FunctionEnd