; NSIS 安装钩子：把 WebView2Loader.dll 从 resources 子目录复制到主程序同级目录。
;
; Windows-gnu 工具链下 tauri-cli 不会自动把 WebView2Loader.dll 打进 NSIS 包，
; 这里通过 bundle.resources 让它随包分发，再在安装后复制到 exe 同级，
; 否则程序启动时报"找不到 WebView2Loader.dll，无法继续执行代码"。

!macro NSIS_HOOK_POSTINSTALL
  ; 兼容已安装过旧版本、或用户手动删除的情况
  IfFileExists "$INSTDIR\resources\WebView2Loader.dll" 0 +3
    CopyFiles /SILENT "$INSTDIR\resources\WebView2Loader.dll" "$INSTDIR\WebView2Loader.dll"
    Delete "$INSTDIR\resources\WebView2Loader.dll"
!macroend
