//! An app that ships its own fonts can keep the system's out
//! (`svg::own_fonts_only`). In a test binary of its own, since
//! the font list is one per process.

use zigzag::document::{default_font, font_families};
use zigzag::svg;

/// The families of the fonts that come with ZigZag, sorted as
/// `font_families` sorts them.
fn shipped() -> Vec<String> {
    let dir = svg::bundled_font_dir().expect("the fonts folder");
    let list: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("fonts.json")).unwrap()).unwrap();
    let mut v: Vec<String> = list["fonts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["family"].as_str().unwrap().to_string())
        .collect();
    v.sort_by_key(|s| s.to_lowercase());
    v
}

#[test]
fn without_the_systems_fonts_only_the_named_ones_are_there() {
    if std::env::var_os("ZIGZAG_FONT_DIR").is_some() {
        return;
    }
    // A font the app names before anything is read, and one after.
    let dir = svg::bundled_font_dir().unwrap();
    svg::use_fonts(vec![dir.join("oswald.ttf")]);
    let with = font_families();
    assert!(shipped().iter().all(|f| with.contains(f)), "{with:?}");

    svg::own_fonts_only(Some("Oswald"));
    assert_eq!(font_families(), shipped());
    assert_eq!(default_font(), "Oswald");
    assert_eq!(svg::add_fonts(&[dir.join("cookie.ttf")]), 1);
    // Read again (back on, then off): every font named so far is still
    // there, and nothing else.
    svg::own_fonts_only(None);
    assert_eq!(font_families(), with);
    svg::own_fonts_only(Some("Oswald"));
    assert_eq!(font_families(), shipped());
    // Text in a font that isn't there, or in sans-serif, is set in the
    // stand-in: the same outlines as in Oswald.
    let text = |family: &str| {
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="100mm" height="100mm" viewBox="0 0 100 100"><text x="10" y="50" font-size="20" font-family="{family}">Maya</text></svg>"#
        );
        let shapes = svg::load(svg.as_bytes()).unwrap();
        assert!(!shapes.is_empty(), "{family}");
        let b = svg::shapes_bounds(&shapes);
        [b.min.x, b.min.y, b.max.x, b.max.y]
    };
    let oswald = text("Oswald");
    for family in [
        "No Such Font",
        "Helvetica, sans-serif",
        "serif",
        "DejaVu Sans",
    ] {
        assert_eq!(text(family), oswald, "{family}");
    }
}
