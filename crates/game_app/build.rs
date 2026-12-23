//! Gives the Windows executable its icon: `packaging/icon/revolution.ico` becomes a
//! resource of the `.exe`, which is what Explorer, the task bar and Steam show.
//! On every other system this does nothing; macOS takes its icon from the `.app`
//! bundle (`scripts/bundle-macos.sh`).

use std::io;

const ICON: &str = "../../packaging/icon/revolution.ico";

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed={ICON}");
    println!("cargo::rerun-if-changed=build.rs");
    #[expect(
        clippy::disallowed_methods,
        reason = "a build script learns its target from cargo's environment; \
                  nothing of it reaches the game"
    )]
    let target = std::env::var("CARGO_CFG_TARGET_OS");
    if target.as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon(ICON);
        resource.compile()?;
    }
    Ok(())
}
