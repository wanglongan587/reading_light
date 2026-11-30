use std::{fs, path::PathBuf};

fn main() -> anyhow::Result<()> {
    let path = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "web/src/bridge.generated.ts".into()),
    );
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let content = glow_core::bridge::render_typescript_bindings();
    fs::write(&path, content.as_bytes())?;
    Ok(())
}
