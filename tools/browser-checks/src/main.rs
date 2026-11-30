//! Browser test scenarios are maintained in Rust. Python only transports browser operations.
mod driver;
mod dubbing;
mod menus;
mod navigation;

use driver::{Browser, Result};
use std::{env, fs, path::PathBuf, time::SystemTime};

fn main() -> Result<()> {
    let quick = env::args().skip(1).any(|arg| arg == "--quick");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()?;
    let artifacts = env::var_os("AGV_PARITY_EVIDENCE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            env::temp_dir().join(format!(
                "agv-rust-browser-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap()
                    .as_millis()
            ))
        });
    fs::create_dir_all(&artifacts)?;
    println!("Rust browser checks; artifacts={}", artifacts.display());
    let mut browser = Browser::new(&root, artifacts)?;
    dubbing::run(&mut browser)?;
    menus::lifecycle(&mut browser)?;
    navigation::run(&mut browser)?;
    menus::parity(&mut browser, quick)?;
    println!("All Rust browser scenarios passed.");
    Ok(())
}
