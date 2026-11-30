#[path = "../color_scheme.rs"]
mod color_scheme;
#[path = "../theme_catalog.rs"]
mod theme_catalog;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for (id, _, seed, _) in theme_catalog::THEMES {
        for (mode, dark) in [("light", false), ("dark", true)] {
            for (role, color) in color_scheme::colors(seed, dark, *id == "graphite")? {
                println!("{id}\t{mode}\t{role}\t{color}");
            }
        }
    }
    Ok(())
}
