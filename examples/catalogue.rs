//! Everything an interface needs to know, as JSON: the rows with their positions and effects,
//! and the lists for drop-downs.
//!
//! `cargo run --example catalogue > catalogue.json`

fn main() {
    let everything = serde_json::json!({
        "rows": autounattend::catalogue(),
        "languages": autounattend::languages(),
        "keyboards": autounattend::keyboards(),
        "timeZones": autounattend::time_zones(),
        "editions": autounattend::editions(),
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&everything).expect("the catalogue always serializes")
    );
}
