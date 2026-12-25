use std::env;
use std::path::PathBuf;
use std::process::Command;

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(status) = Command::new("rc.exe").arg("/?").output() {
        if status.status.success() || !status.stdout.is_empty() || !status.stderr.is_empty() {
            return Some(PathBuf::from("rc.exe"));
        }
    }
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(&kits) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        for dir in versions.into_iter().rev() {
            let candidate = dir.join("x64").join("rc.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=assets/aero.rc");
    println!("cargo:rerun-if-changed=assets/aero.ico");
    println!("cargo:rerun-if-changed=assets/aero.manifest");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let Some(rc) = find_rc_exe() else {
        println!("cargo:warning=rc.exe não encontrado; recurso de ícone/manifesto ignorado.");
        return;
    };

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let res_path = out_dir.join("aero.res");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let rc_file = manifest_dir.join("assets").join("aero.rc");

    // Versão única (Cargo.toml) também no recurso VERSIONINFO do executável.
    let versao = env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let nums: Vec<u32> = versao
        .split(['.', '-', '+'])
        .take(3)
        .map(|n| n.parse().unwrap_or(0))
        .collect();
    let (a, b, c) = (nums[0], nums.get(1).copied().unwrap_or(0), nums.get(2).copied().unwrap_or(0));
    std::fs::write(
        out_dir.join("versao.h"),
        format!(
            "#define AERO_VER_NUM {a},{b},{c},0\n#define AERO_VER_STR \"{a}.{b}.{c}\"\n#define AERO_VER_FILE \"{a}.{b}.{c}.0\"\n"
        ),
    )
    .expect("versao.h");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");

    let status = Command::new(rc)
        .current_dir(manifest_dir.join("assets"))
        .arg("/nologo")
        .arg(format!("/i{}", out_dir.display()))
        .arg(format!("/fo{}", res_path.display()))
        .arg(&rc_file)
        .status()
        .expect("Falha ao executar rc.exe");

    if !status.success() {
        panic!("rc.exe falhou ao compilar aero.rc");
    }

    println!("cargo:rustc-link-arg-bins={}", res_path.display());
}
