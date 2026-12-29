//! Windows: links the Visual C++ runtime into the program. A clean install
//! doesn't have `VCRUNTIME140.dll`, and without it nothing here would start.
//!
//! Also records the release this daemon belongs to: the app's version, which
//! names the release, moves without the daemon's.

fn main() {
    static_vcruntime::metabuild();

    let package = "../../apps/desktop/package.json";
    println!("cargo:rerun-if-changed={package}");
    let version = std::fs::read_to_string(package).ok().and_then(|text| {
        let line = text.lines().find(|l| l.trim().starts_with("\"version\""))?;
        Some(line.split('"').nth(3)?.to_string())
    });
    if let Some(version) = version {
        println!("cargo:rustc-env=LOCDEV_RELEASE={version}");
    }
}
