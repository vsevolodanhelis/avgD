//! Build-time Windows glue:
//! - copies the WebView2 loader DLL next to the built `avgd.exe`;
//! - embeds the application icon and VERSIONINFO resource into the executable
//!   (version is taken from `CARGO_PKG_VERSION`, so it always matches the crate).

use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=resources/WebView2Loader.dll");
    println!("cargo:rerun-if-changed=resources/avgd.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let res_dir = manifest.join("resources");
    let Some(out_dir) = std::env::var_os("OUT_DIR").map(PathBuf::from) else { return };
    let Some(profile_dir) = out_dir.ancestors().find(|p| {
        matches!(p.file_name().and_then(|n| n.to_str()), Some("debug") | Some("release"))
    }) else {
        return;
    };

    // 1) WebView2Loader.dll next to the executable.
    let src_dll = res_dir.join("WebView2Loader.dll");
    let dst_dll = profile_dir.join("WebView2Loader.dll");
    if let Err(e) = std::fs::copy(&src_dll, &dst_dll) {
        println!("cargo:warning=Не вдалося скопіювати WebView2Loader.dll у {}: {e}", profile_dir.display());
    }

    // 2) Icon + VERSIONINFO resources.
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let parts: Vec<&str> = version.split('.').collect();
    let num = |i: usize| -> u32 { parts.get(i).and_then(|p| p.parse::<u32>().ok()).unwrap_or(0) };
    let (maj, min, pat) = (num(0), num(1), num(2));
    let icon = res_dir.join("avgd.ico").display().to_string().replace('\\', "/");
    let rc_text = format!(
        "1 ICON \"{icon}\"\n\
         1 VERSIONINFO\n\
         FILEVERSION {maj},{min},{pat},0\n\
         PRODUCTVERSION {maj},{min},{pat},0\n\
         FILEOS 0x40004\n\
         FILETYPE 0x1\n\
         BEGIN\n\
           BLOCK \"StringFileInfo\"\n\
           BEGIN\n\
             BLOCK \"040904B0\"\n\
             BEGIN\n\
               VALUE \"CompanyName\", \"AvgD\"\n\
               VALUE \"FileDescription\", \"AvgD - PEP registry\"\n\
               VALUE \"FileVersion\", \"{version}\"\n\
               VALUE \"InternalName\", \"avgd\"\n\
               VALUE \"LegalCopyright\", \"(c) 2026 AvgD. All rights reserved.\"\n\
               VALUE \"OriginalFilename\", \"avgd.exe\"\n\
               VALUE \"ProductName\", \"AvgD\"\n\
               VALUE \"ProductVersion\", \"{version}\"\n\
             END\n\
           END\n\
           BLOCK \"VarFileInfo\"\n\
           BEGIN\n\
             VALUE \"Translation\", 0x409, 1200\n\
           END\n\
         END\n"
    );
    let rc_path = out_dir.join("avgd.rc");
    if let Err(e) = std::fs::write(&rc_path, rc_text) {
        println!("cargo:warning=Не вдалося записати avgd.rc: {e}");
        return;
    }
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let obj_path = out_dir.join(if target_env == "msvc" { "avgd.res" } else { "avgd_rc.o" });
    let status = if target_env == "msvc" {
        let rc = std::env::var("RC").unwrap_or_else(|_| "rc.exe".to_string());
        Command::new(rc)
            .arg("/nologo")
            .arg("/fo")
            .arg(&obj_path)
            .arg(&rc_path)
            .status()
    } else {
        let windres = std::env::var("RC").unwrap_or_else(|_| "windres".to_string());
        Command::new(windres)
            .arg("-I")
            .arg(&res_dir)
            .arg("-i")
            .arg(&rc_path)
            .arg("-O")
            .arg("coff")
            .arg("-o")
            .arg(&obj_path)
            .status()
    };
    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg={}", obj_path.display());
        }
        Ok(s) => println!("cargo:warning=Не вдалося скомпілювати ресурси avgd.rc (код {s})"),
        Err(e) => println!("cargo:warning=Не знайдено компілятор ресурсів Windows ({e}); exe буде без іконки/версії"),
    }
}
