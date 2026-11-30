//! Shared native/WASM Material 3 color calculation, with the original 2021 spec.
use material_colors::{
    color::Rgb,
    dynamic_color::MaterialDynamicColors,
    hct::Hct,
    scheme::variant::{SchemeNeutral, SchemeTonalSpot},
};

pub fn colors(seed: &str, dark: bool, neutral: bool) -> Result<Vec<(String, String)>, String> {
    let rgb = seed
        .parse::<Rgb>()
        .map_err(|e| format!("Invalid theme seed: {e}"))?;
    let hct = Hct::new(rgb);
    let scheme = if neutral {
        SchemeNeutral::new(hct, dark, Some(0.0)).scheme
    } else {
        SchemeTonalSpot::new(hct, dark, Some(0.0)).scheme
    };
    macro_rules! roles {($($role:ident),* $(,)?)=>{vec![$((stringify!($role).replace('_',"-"),format!("#{}",MaterialDynamicColors::$role().get_rgb(&scheme).as_hex()))),*]};}
    Ok(roles![
        primary,
        on_primary,
        primary_container,
        on_primary_container,
        secondary,
        on_secondary,
        secondary_container,
        on_secondary_container,
        tertiary,
        on_tertiary,
        tertiary_container,
        on_tertiary_container,
        surface,
        surface_dim,
        surface_bright,
        surface_container_lowest,
        surface_container_low,
        surface_container,
        surface_container_high,
        surface_container_highest,
        on_surface,
        on_surface_variant,
        outline,
        outline_variant,
        error,
        on_error,
        error_container,
        on_error_container,
        inverse_surface,
        inverse_on_surface,
        inverse_primary
    ])
}
