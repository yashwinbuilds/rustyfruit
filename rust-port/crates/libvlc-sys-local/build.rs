use std::env;
use std::path::{Path, PathBuf};

fn clean_path(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_owned()
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("workspace root");
    let vlc_sdk = repo_root.join("reference").join("vlc-win64").join("sdk");
    let include_dir = vlc_sdk.join("include");
    let lib_dir = vlc_sdk.join("lib");
    let wrapper_h = include_dir.join("vlc").join("vlc.h");

    let include_str = clean_path(&include_dir);
    let lib_str = clean_path(&lib_dir);
    let wrapper_str = clean_path(&wrapper_h);

    assert!(
        wrapper_h.is_file(),
        "Missing libVLC SDK header at {wrapper_str}"
    );
    assert!(
        lib_dir.join("libvlc.lib").is_file(),
        "Missing libvlc.lib at {lib_str}"
    );

    println!("cargo:rerun-if-changed={wrapper_str}");
    println!("cargo:rerun-if-changed={include_str}");
    println!("cargo:rerun-if-env-changed=LIBCLANG_PATH");

    // Link libvlc import library from SDK
    println!("cargo:rustc-link-search=native={lib_str}");
    let target = env::var("TARGET").unwrap_or_default();
    println!("cargo:rustc-link-lib=dylib=libvlc");

    let mut builder = bindgen::Builder::default()
        .header(&wrapper_str)
        .clang_arg(format!("-I{include_str}"))
        .allowlist_function("libvlc_.*")
        .allowlist_type("libvlc_.*")
        .allowlist_var("libvlc_.*|LIBVLC_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .derive_debug(true)
        .derive_copy(true)
        .derive_default(false);

    if target.contains("windows-gnu") {
        let tools_dir = repo_root.join("tools");
        if let Ok(entries) = std::fs::read_dir(&tools_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name.to_string_lossy().starts_with("llvm-mingw") {
                    let mingw_inc = entry.path().join("x86_64-w64-mingw32").join("include");
                    let clang_res_inc = entry.path().join("lib").join("clang");
                    builder = builder.clang_arg("--target=x86_64-w64-mingw32");
                    if let Ok(vers) = std::fs::read_dir(&clang_res_inc) {
                        for v in vers.flatten() {
                            let res = v.path().join("include");
                            if res.is_dir() {
                                builder =
                                    builder.clang_arg(format!("-isystem{}", clean_path(&res)));
                            }
                        }
                    }
                    if mingw_inc.is_dir() {
                        builder = builder
                            .clang_arg(format!("-isystem{}", clean_path(&mingw_inc)));
                    }
                    break;
                }
            }
        }
    }

    let bindings = builder
        .generate()
        .expect("bindgen failed to generate libVLC bindings");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let out_path = out_dir.join("bindings.rs");
    bindings
        .write_to_file(&out_path)
        .expect("failed to write bindings.rs");

    // Compile tiny C va_list trampoline for libvlc_log_set (D-010).
    let shim_c = manifest_dir.join("src").join("log_shim.c");
    println!("cargo:rerun-if-changed={}", clean_path(&shim_c));
    if target.contains("windows-gnu") {
        let tools_dir = repo_root.join("tools");
        let mut clang_bin = None;
        let mut ar_bin = None;
        let mut clang_res_inc_opt = None;
        if let Ok(entries) = std::fs::read_dir(&tools_dir) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy().starts_with("llvm-mingw") {
                    let bin = entry.path().join("bin");
                    let c = bin.join("clang.exe");
                    let a = bin.join("llvm-ar.exe");
                    if c.is_file() && a.is_file() {
                        clang_bin = Some(c);
                        ar_bin = Some(a);
                        let res_root = entry.path().join("lib").join("clang");
                        if let Ok(vers) = std::fs::read_dir(&res_root) {
                            for v in vers.flatten() {
                                let inc = v.path().join("include");
                                if inc.is_dir() {
                                    clang_res_inc_opt = Some(inc);
                                    break;
                                }
                            }
                        }
                        break;
                    }
                }
            }
        }
        let clang = clang_bin.expect("missing clang.exe under tools/llvm-mingw*/bin");
        let ar = ar_bin.expect("missing llvm-ar.exe under tools/llvm-mingw*/bin");
        let obj = out_dir.join("log_shim.o");
        let lib = out_dir.join("liblogshim.a");

        let mut cmd = std::process::Command::new(&clang);
        cmd.arg("-c")
            .arg("-O2")
            .arg("-ffreestanding")
            .arg("-fno-builtin")
            .arg("-fno-stack-protector")
            .arg("--target=x86_64-w64-mingw32")
            .arg("-nostdinc");
        if let Some(inc) = clang_res_inc_opt {
            cmd.arg(format!("-isystem{}", clean_path(&inc)));
        }
        let status = cmd
            .arg(clean_path(&shim_c))
            .arg("-o")
            .arg(clean_path(&obj))
            .status()
            .expect("failed to invoke clang for log_shim.c");
        assert!(status.success(), "clang failed compiling log_shim.c");

        let ar_status = std::process::Command::new(&ar)
            .arg("rcs")
            .arg(clean_path(&lib))
            .arg(clean_path(&obj))
            .status()
            .expect("failed to invoke llvm-ar for liblogshim.a");
        assert!(ar_status.success(), "llvm-ar failed creating liblogshim.a");

        println!("cargo:rustc-link-search=native={}", clean_path(&out_dir));
        println!("cargo:rustc-link-lib=static=logshim");
    }
}
