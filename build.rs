use std::env;
use std::path::PathBuf;
use std::process::Command;
fn main() {
    for file in [
        "app.rc",
        "app.manifest",
        "art/Alice.ico",
        "LICENSE",
        "THIRD-PARTY.txt",
    ] {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join(r"Windows Kits\10\bin");
    let mut tools = Vec::new();
    if let Ok(list) = kits.read_dir() {
        for child in list.flatten() {
            let exe = child.path().join(r"x64\rc.exe");
            if exe.is_file() {
                tools.push(exe)
            }
        }
    }
    tools.sort();
    let rc = env::var_os("RC")
        .map(PathBuf::from)
        .or_else(|| tools.pop())
        .unwrap_or_else(|| "rc.exe".into());
    let res = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("walk.res");
    let ok = Command::new(&rc)
        .args(["/nologo", "/fo"])
        .arg(&res)
        .arg("app.rc")
        .status()
        .expect("Windows SDK rc.exe is required");
    assert!(ok.success(), "rc.exe failed for app.rc");
    println!("cargo:rustc-link-arg-bin=alice-walk=/MANIFEST:NO");
    println!("cargo:rustc-link-arg-bin=alice-walk={}", res.display());
}
