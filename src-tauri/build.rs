#[cfg(target_os = "windows")]
use std::fs;
#[cfg(target_os = "windows")]
use std::path::{Path, PathBuf};

fn main() {
    #[cfg(not(target_os = "windows"))]
    {
        tauri_build::build();
        return;
    }

    #[cfg(target_os = "windows")]
    windows_build();
}

#[cfg(target_os = "windows")]
fn windows_build() {
    // tauri_build::try_build panics inside WindowsResource::compile() when windres fails
    // because MinGW gcc preprocessor is broken. We catch the panic, then compile
    // resource.rc manually with --preprocessor set to a bat wrapper.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        tauri_build::try_build(tauri_build::Attributes::new())
    }));

    match result {
        Ok(Ok(())) => {}
        _ => {
            let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR not set");
            let rc_path = std::path::Path::new(&out_dir).join("resource.rc");
            if !rc_path.exists() {
                eprintln!("resource.rc not found, tauri_build may have failed early");
                return;
            }

            let pwd = std::env::current_dir().unwrap();
            let preprocessor = pwd.join("preprocessor.bat");
            let lib_a = std::path::Path::new(&out_dir).join("libresource.a");

            let status = std::process::Command::new("D:\\softwares\\mingw64\\bin\\windres.exe")
                .args([
                    "--input",
                    rc_path.to_str().unwrap(),
                    "--output-format=coff",
                    "--target",
                    "pe-x86-64",
                    "-c",
                    "65001",
                    "--output",
                    lib_a.to_str().unwrap(),
                    "--include-dir",
                    &out_dir,
                    "--preprocessor",
                    preprocessor.to_str().unwrap(),
                ])
                .status()
                .expect("failed to run windres");
            if !status.success() {
                panic!("windres manual compilation failed (exit={status})");
            }
            println!("cargo:rustc-link-arg-bins={}", lib_a.display());
        }
    }

    copy_webview2_loader();
}

#[cfg(target_os = "windows")]
fn copy_webview2_loader() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR not set");
    let profile = std::env::var("PROFILE").expect("PROFILE not set");
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH not set");

    let loader_arch = match arch.as_str() {
        "x86_64" => "x64",
        "x86" => "x86",
        "aarch64" => "arm64",
        _ => return,
    };

    let target_dir = Path::new(&manifest_dir).join("target").join(&profile);
    let build_dir = target_dir.join("build");
    let Some(loader_path) = find_webview2_loader(&build_dir, loader_arch) else {
        println!(
            "cargo:warning=WebView2Loader.dll not found under {}",
            build_dir.display()
        );
        return;
    };

    let output_path = target_dir.join("WebView2Loader.dll");
    if let Err(error) = fs::copy(&loader_path, &output_path) {
        panic!(
            "failed to copy {} to {}: {}",
            loader_path.display(),
            output_path.display(),
            error
        );
    }
}

#[cfg(target_os = "windows")]
fn find_webview2_loader(build_dir: &Path, loader_arch: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(build_dir).ok()?;

    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = path.file_name()?.to_str()?;
        if !file_name.starts_with("webview2-com-sys-") {
            continue;
        }

        let candidate = path
            .join("out")
            .join(loader_arch)
            .join("WebView2Loader.dll");
        if candidate.exists() {
            return Some(candidate);
        }
    }

    None
}
