use std::path::PathBuf;
use std::process::Command;

fn main() {
    slint_build::compile("ui/app.slint").expect("failed to compile ui/app.slint");

    println!("cargo:rerun-if-changed=assets/rustplay-logo.png");
    println!("cargo:rerun-if-changed=assets/rustplay.ico");
    println!("cargo:rerun-if-changed=assets/rustplay.rc");

    #[cfg(windows)]
    embed_windows_icon();
}

#[cfg(windows)]
fn embed_windows_icon() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc_path = manifest_dir.join("assets").join("rustplay.rc");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let out_obj = out_dir.join("rustplay_icon.o");

    let repo_windres = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .join("tools")
        .join("llvm-mingw-20261215-ucrt-x86_64")
        .join("bin")
        .join("x86_64-w64-mingw32-windres.exe");

    let windres = if repo_windres.is_file() {
        repo_windres
    } else {
        PathBuf::from("x86_64-w64-mingw32-windres.exe")
    };

    match Command::new(&windres)
        .args(["-O", "coff", "-I"])
        .arg(manifest_dir.join("assets"))
        .arg(&rc_path)
        .arg(&out_obj)
        .status()
    {
        Ok(st) if st.success() => {
            println!("cargo:rustc-link-arg-bins={}", out_obj.display());
        }
        Ok(st) => {
            println!("cargo:warning=windres exited with {st}; rustplay.exe icon not embedded");
        }
        Err(e) => {
            println!("cargo:warning=windres not available ({e}); rustplay.exe icon not embedded");
        }
    }
}
