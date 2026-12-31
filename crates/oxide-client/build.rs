fn main() {
    println!("cargo:rerun-if-changed=../../assets/client.ico");
    build_identity();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("../../assets/client.ico")
            .set("ProductName", "Oxide Client")
            .set("FileDescription", "Oxide Client for Minecraft Beta 1.7.3")
            .set("FileVersion", env!("CARGO_PKG_VERSION"))
            .set("ProductVersion", env!("CARGO_PKG_VERSION"))
            .compile()
            .expect("compile the Windows executable icon resource");
        // Windows gives the main thread 1 MiB, which a debug build overflows while starting
        // the renderer and which Beta's nested fluid ticks can come near; 8 MiB as on Linux.
        let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
        let stack = if msvc {
            "/STACK:8388608"
        } else {
            "-Wl,--stack,8388608"
        };
        println!("cargo:rustc-link-arg-bins={stack}");
    }
    // The browser build's stack defaults to 1 MiB; give it the same 8 MiB.
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg-bins=-zstack-size=8388608");
    }
    // Android 15+ devices can use 16 KiB memory pages; arm64 shared libraries
    // need at least 16 KiB segment alignment to load on those kernels.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android")
        && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("aarch64")
    {
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,max-page-size=16384");
        println!("cargo:rustc-link-arg-cdylib=-Wl,-z,common-page-size=16384");
    }
}

/// Records the build for benchmark reports: the git revision and whether tracked files
/// differ from it, the compiler, target and profile. Missing git or rustc leaves "unknown".
fn build_identity() {
    // A directory makes Cargo rescan it, so the dirty flag follows source edits.
    for path in ["src", "Cargo.toml", "../../.git/HEAD", "../../.git/index"] {
        println!("cargo:rerun-if-changed={path}");
    }
    let run = |program: &str, args: &[&str]| {
        std::process::Command::new(program)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    };
    let revision = run("git", &["rev-parse", "HEAD"]);
    let dirty = revision
        .as_ref()
        .and_then(|_| run("git", &["status", "--porcelain", "--untracked-files=no"]))
        .map(|status| if status.is_empty() { "false" } else { "true" });
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let env = |key: &str| std::env::var(key).unwrap_or_else(|_| "unknown".into());
    // The OxidePE patch version lives in PE_VERSION as the base version (e.g. "0.3.0");
    // the profile decides the -dev form, so dev builds report "-dev" and release
    // builds report the plain version.
    let pe_version_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("PE_VERSION");
    println!("cargo:rerun-if-changed={}", pe_version_path.display());
    let pe_version = std::fs::read_to_string(&pe_version_path)
        .unwrap_or_else(|error| panic!("reading {}: {error}", pe_version_path.display()))
        .trim()
        .to_owned();
    if pe_version.is_empty() {
        panic!("{} is empty", pe_version_path.display());
    }
    // Cargo reports debug profiles as "debug" and release profiles as "release".
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "debug".into());
    let pe_version = if (profile.contains("dev") || profile.contains("debug")) && !pe_version.ends_with("-dev") {
        format!("{pe_version}-dev")
    } else {
        pe_version
    };
    println!("cargo:rustc-env=PE_VERSION={pe_version}");
    for (key, value) in [
        (
            "OXIDE_GIT_REVISION",
            revision.unwrap_or_else(|| "unknown".into()),
        ),
        ("OXIDE_GIT_DIRTY", dirty.unwrap_or("unknown").into()),
        (
            "OXIDE_RUSTC_VERSION",
            run(&rustc, &["-V"]).unwrap_or_else(|| "unknown".into()),
        ),
        ("OXIDE_BUILD_TARGET", env("TARGET")),
        ("OXIDE_BUILD_PROFILE", env("PROFILE")),
        ("OXIDE_OPT_LEVEL", env("OPT_LEVEL")),
    ] {
        println!("cargo:rustc-env={key}={value}");
    }
}
