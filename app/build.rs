fn main() {
    println!("cargo:rerun-if-changed=app_icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let mut res = winres::WindowsResource::new();
        res.set_icon("app_icon.ico");
        res.set("ProductName", "GlassDock");
        res.set("FileDescription", "GlassDock - Mac-style dock and dynamic notch for Windows");
        res.set(
            "LegalCopyright",
            "Copyright (c) 2026 GlassDock contributors. MIT License.",
        );
        res.set_manifest(
            r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>"#,
        );

        // When cross-compiling on macOS/Linux with the GNU toolchain, point winres
        // at the target-prefixed MinGW tools instead of the bare `windres`/`ar` names.
        let host = std::env::var("HOST").unwrap_or_default();
        let target = std::env::var("TARGET").unwrap_or_default();
        if !host.contains("windows") && target.ends_with("-windows-gnu") {
            let prefix = if target.starts_with("x86_64") {
                "x86_64-w64-mingw32"
            } else if target.starts_with("aarch64") {
                "aarch64-w64-mingw32"
            } else if target.starts_with("i686") {
                "i686-w64-mingw32"
            } else {
                ""
            };
            if !prefix.is_empty() {
                res.set_windres_path(&format!("{prefix}-windres"));
                res.set_ar_path(&format!("{prefix}-ar"));
            }
        }

        match res.compile() {
            Ok(()) => {
                // GNU ld can skip an archive member with no referenced symbols, so pass the
                // compiled resource object straight to the linker as well.
                if let Ok(out_dir) = std::env::var("OUT_DIR") {
                    let obj = std::path::Path::new(&out_dir).join("resource.o");
                    if obj.exists() {
                        println!("cargo:rustc-link-arg-bins={}", obj.display());
                    }
                }
            }
            Err(e) => eprintln!("Warning: failed to compile Windows resources: {}", e),
        }
    }
}
