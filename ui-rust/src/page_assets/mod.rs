//! Native generators for the browser's standard HTML and CSS output formats.
pub mod markup;
pub mod styles;
pub mod stylesheet;
pub mod views;

pub fn write(path: &std::path::Path, value: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, value)
}
