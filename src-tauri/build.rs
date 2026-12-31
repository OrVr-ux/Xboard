fn main() {
    // 修复 Windows-gnu 目标下 tauri-build 的两个问题：
    //
    // 1) tauri-build 用 `OUT_DIR` 上溯三级推算 target 目录，但 Cargo 给出的
    //    OUT_DIR 混用 `\` 与 `/`（如 `...\build\x-board/<hash>\out`），在 Windows 上
    //    上溯结果会停在 `build` 而非 `release`，随后 `read_dir("<...>/build/build")`
    //    因目录不存在而失败（"系统找不到指定的路径"）。
    //
    // 2) 同一段代码会在 `<target>/build/webview2-com-sys-*/out/<arch>/` 下查找
    //    WebView2Loader.dll 并复制到 `<target>/`。若第 1 步只是创建一个空目录来
    //    绕过报错，DLL 就不会被复制，最终安装包缺少 WebView2Loader.dll，
    //    程序启动时报"找不到 WebView2Loader.dll"。
    //
    // 这里做两件事：补齐 tauri-build 期望存在的 `<target>/build/build` 目录，
    // 并按 Cargo 实际布局精确算出 target 目录，把 DLL 复制到位。
    fix_windows_gnu_webview2_loader();

    tauri_build::build()
}

/// Windows-gnu 目标下，把 WebView2Loader.dll 复制到 target 目录，确保被打进安装包。
fn fix_windows_gnu_webview2_loader() {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    if std::env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    let Some(out_dir) = std::env::var_os("OUT_DIR") else {
        return;
    };

    // OUT_DIR 形如 <target>/<profile>/build/<pkg>/<hash>/out，统一分隔符后上溯 4 级
    // 才是 <target>/<profile>（tauri-build 只上溯 3 级，是它出错的根因）。
    let normalized = out_dir.to_string_lossy().replace('/', "\\");
    let mut cur = std::path::PathBuf::from(&normalized);
    for _ in 0..4 {
        match cur.parent() {
            Some(p) => cur = p.to_path_buf(),
            None => return,
        }
    }
    let profile_dir = cur;
    let build_dir = profile_dir.join("build");
    if !build_dir.is_dir() {
        return;
    }

    // tauri-build 会上溯 3 级得到 `<target>/<profile>/build`，再 join("build")。
    // 该目录在 Cargo 布局中并不存在，需补齐，否则 build script 直接失败。
    let _ = std::fs::create_dir_all(build_dir.join("build"));

    let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("x86") => "x86",
        Ok("aarch64") => "arm64",
        _ => return,
    };

    let dest = profile_dir.join("WebView2Loader.dll");
    if dest.exists() {
        return;
    }

    // 实际布局为 <target>/build/webview2-com-sys-<hash>/out/<arch>/WebView2Loader.dll，
    // 哈希目录名不确定，逐层查找。
    let Ok(entries) = std::fs::read_dir(&build_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.to_string_lossy().contains("webview2-com-sys") {
            continue;
        }
        // 情况一：out 直接位于 webview2-com-sys-<hash>/out
        let direct = path.join("out").join(arch).join("WebView2Loader.dll");
        if direct.exists() {
            let _ = std::fs::copy(&direct, &dest);
            return;
        }
        // 情况二：再套一层哈希目录 webview2-com-sys/<hash>/out
        let Ok(subs) = std::fs::read_dir(&path) else {
            continue;
        };
        for sub in subs.flatten() {
            let nested = sub.path().join("out").join(arch).join("WebView2Loader.dll");
            if nested.exists() {
                let _ = std::fs::copy(&nested, &dest);
                return;
            }
        }
    }
}
