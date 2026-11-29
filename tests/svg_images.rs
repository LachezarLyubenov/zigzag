// Added for EmbroIQ, 2026-11-29 (see CHANGES.md).
//
//! An SVG's `<image>` is never loaded: not a file it names, nor a picture
//! or an SVG (gzipped or not) inside a `data:` URL. The rest of the file
//! still opens.

use std::sync::mpsc;
use std::time::Duration;
use zigzag::document::{Document, Placement};
use zigzag::svg::{load, parse_tree};

const RECT: &str = r##"<rect x="5" y="5" width="30" height="30" fill="#1f5fbf"/>"##;

fn svg_with(image: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="40mm" height="40mm" viewBox="0 0 40 40">{image}{RECT}</svg>"##
    )
}

fn image_href(href: &str) -> String {
    svg_with(&format!(
        r#"<image x="0" y="0" width="10" height="10" xlink:href="{href}"/>"#
    ))
}

/// How many pictures usvg put in the tree of `svg`.
fn pictures(svg: &str) -> usize {
    fn count(g: &usvg::Group) -> usize {
        g.children()
            .iter()
            .map(|n| match n {
                usvg::Node::Group(g) => count(g),
                usvg::Node::Image(_) => 1,
                _ => 0,
            })
            .sum()
    }
    count(parse_tree(svg.as_bytes()).unwrap().root())
}

/// The smallest PNG: signature and an IHDR for a 1 x 1 image.
fn png_1px() -> Vec<u8> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&[0, 0, 0, 13]);
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&[0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0]);
    png.extend_from_slice(&[0x1F, 0x15, 0xC4, 0x89]);
    png
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if c.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A valid gzip file of `data` (one stored deflate block, so under 64 KB).
fn gzip(data: &[u8]) -> Vec<u8> {
    let len = u16::try_from(data.len()).unwrap();
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff, 0x01];
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&(!len).to_le_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(data).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

#[test]
fn a_local_file_an_image_names_is_not_read() {
    let dir = std::env::temp_dir().join(format!("zigzag-images-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("there.png");
    std::fs::write(&png, png_1px()).unwrap();
    let sub = dir.join("there.svg");
    std::fs::write(&sub, svg_with("")).unwrap();
    for path in [&png, &sub] {
        let svg = image_href(&path.display().to_string());
        assert_eq!(pictures(&svg), 0, "{} was read", path.display());
        assert_eq!(
            load(svg.as_bytes()).unwrap().len(),
            1,
            "the rect still opens"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Left to itself usvg reads `/dev/zero` until memory runs out. If that
/// ever comes back, stop the whole test run rather than let it go on.
#[cfg(unix)]
#[test]
fn an_image_naming_dev_zero_is_not_read() {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let svg = image_href("/dev/zero");
        tx.send((pictures(&svg), load(svg.as_bytes()).unwrap().len()))
            .unwrap();
    });
    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(got) => assert_eq!(got, (0, 1)),
        Err(_) => {
            eprintln!("an <image> naming /dev/zero is being read");
            std::process::abort();
        }
    }
}

#[test]
fn a_picture_or_svg_inside_the_file_is_not_loaded() {
    let inner = svg_with("");
    for href in [
        format!("data:image/png;base64,{}", base64(&png_1px())),
        format!("data:image/svg+xml;base64,{}", base64(inner.as_bytes())),
        format!(
            "data:image/svg+xml;base64,{}",
            base64(&gzip(inner.as_bytes()))
        ),
        format!("data:text/plain;base64,{}", base64(&gzip(inner.as_bytes()))),
    ] {
        let svg = image_href(&href);
        assert_eq!(pictures(&svg), 0, "{href} was loaded");
        assert_eq!(load(svg.as_bytes()).unwrap().len(), 1);
    }
}

#[test]
fn a_design_opens_and_takes_artwork_without_its_pictures() {
    let png = format!("data:image/png;base64,{}", base64(&png_1px()));
    let doc = Document::from_svg(&image_href(&png), "pictured", None).unwrap();
    assert_eq!(doc.shapes.len(), 1);

    let mut doc = Document::from_svg(&svg_with(""), "plain", None).unwrap();
    let gz = format!(
        "data:image/svg+xml;base64,{}",
        base64(&gzip(svg_with("").as_bytes()))
    );
    let added = doc.add_svg(&image_href(&gz), Placement::default()).unwrap();
    assert_eq!(added.len(), 1, "only the added rect");
    assert!(
        !doc.xml.contains("<image"),
        "no picture is written into the design"
    );
}
