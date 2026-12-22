use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn rc_arch() -> &'static str {
    match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => "x64",
    }
}

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

fn find_in_windows_kits(arch: &str) -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for key in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(dir) = env::var_os(key) {
            roots.push(PathBuf::from(dir).join("Windows Kits").join("10").join("bin"));
        }
    }
    if let Some(dir) = env::var_os("WindowsSdkDir") {
        roots.push(PathBuf::from(dir).join("bin"));
    }

    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.is_dir())
            .collect();
        versions.sort_by(|a, b| {
            let va = version_key(a.file_name());
            let vb = version_key(b.file_name());
            vb.cmp(&va)
        });
        for version in versions {
            let candidate = version.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn version_key(name: Option<&std::ffi::OsStr>) -> Vec<u32> {
    name.and_then(|n| n.to_str())
        .map(|text| text.split('.').filter_map(|part| part.parse().ok()).collect())
        .unwrap_or_default()
}

fn find_rc(arch: &str) -> Option<PathBuf> {
    if let Some(rc) = env::var_os("RC") {
        let rc = PathBuf::from(rc);
        if rc.is_file() {
            return Some(rc);
        }
    }
    find_in_path("rc.exe").or_else(|| find_in_windows_kits(arch))
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let arch = rc_arch();
    let rc_exe = find_rc(arch).unwrap_or_else(|| {
        panic!("could not find rc.exe; install the Windows SDK or set the RC environment variable")
    });

    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let icon = manifest_dir.join("assets").join("icon.ico");
    let rc_file = out_dir.join("tubegrab.rc");
    let res_file = out_dir.join("tubegrab.res");

    let icon_arg = icon.to_string_lossy().replace('\\', "\\\\");
    let contents = format!("1 ICON \"{icon_arg}\"\n");
    fs::write(&rc_file, contents).expect("failed to write resource script");

    let output = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_file)
        .arg(&rc_file)
        .output()
        .unwrap_or_else(|err| panic!("failed to run '{}': {err}", rc_exe.display()));

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        panic!(
            "rc.exe failed with status {}: {}{}",
            output.status, stdout, stderr
        );
    }

    println!("cargo:rustc-link-arg={}", res_file.display());
}
