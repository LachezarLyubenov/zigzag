//! Brother PES (versions 1 and 6) and its embedded PEC stitch block.
//!
//! Byte layout ported from pyembroidery's PesWriter/PecWriter/PecGraphics
//! (MIT License, Copyright (c) 2018 Tatarize).
//
// Modified for EmbroIQ, 2026-11-28: a cut that no move follows is written as a
// move of nothing flagged as a cut, instead of being left out.
// Modified for EmbroIQ, 2026-11-29: PES files are written as version 6 with the
// design's hoop, laid out as PE-Design 6 lays out its own files (`pes_v6_from_stream`).

use super::pec_data::PEC_ICON_BLANK;
use super::{
    Cmd, ExportOptions, Op, StreamOptions, commands, nearest_index, pec_palette, stream_bounds,
};
use crate::design::Design;
use crate::geom::Bounds;

pub const MAX_STEP: f64 = 2047.0;

pub fn stream(d: &Design) -> Vec<Cmd> {
    stream_with(d, &ExportOptions::default())
}

pub fn stream_with(d: &Design, opt: &ExportOptions) -> Vec<Cmd> {
    commands(d, &StreamOptions::new(opt, 120.0))
}

pub fn write_pes(d: &Design) -> Vec<u8> {
    write_pes_with(d, &ExportOptions::default())
}

/// A version 6 PES that names `opt.hoop_mm` as its hoop, or the smallest standard
/// hoop that holds the design when no hoop is given.
pub fn write_pes_with(d: &Design, opt: &ExportOptions) -> Vec<u8> {
    let cmds = stream_with(d, opt);
    let threads: Vec<[u8; 3]> = d.blocks.iter().map(|b| b.color).collect();
    pes_v6_from_stream(&d.name, &cmds, &threads, opt.hoop_mm)
}

pub fn write_pec_file(d: &Design) -> Vec<u8> {
    write_pec_file_with(d, &ExportOptions::default())
}

pub fn write_pec_file_with(d: &Design, opt: &ExportOptions) -> Vec<u8> {
    let cmds = stream_with(d, opt);
    let threads: Vec<[u8; 3]> = d.blocks.iter().map(|b| b.color).collect();
    let mut f = b"#PEC0001".to_vec();
    write_pec(&mut f, &d.name, &cmds, &threads);
    f
}

fn i16le(f: &mut Vec<u8>, v: i64) {
    f.extend_from_slice(&(v as i16 as u16).to_le_bytes());
}
fn u24le(f: &mut Vec<u8>, v: usize) {
    f.extend_from_slice(&(v as u32).to_le_bytes()[..3]);
}
fn f32le(f: &mut Vec<u8>, v: f64) {
    f.extend_from_slice(&(v as f32).to_le_bytes());
}

pub fn pes_from_stream(name: &str, cmds: &[Cmd], threads: &[[u8; 3]]) -> Vec<u8> {
    let mut f: Vec<u8> = Vec::with_capacity(cmds.len() * 4 + 4096);
    f.extend_from_slice(b"#PES0001");
    let b = stream_bounds(cmds);
    let (cx, cy) = ((b.max.x + b.min.x) / 2.0, (b.max.y + b.min.y) / 2.0);
    let (left, top, right, bottom) = (b.min.x - cx, b.min.y - cy, b.max.x - cx, b.max.y - cy);

    let pec_ptr = f.len();
    f.extend_from_slice(&[0; 4]);
    let has_stitches = !cmds.is_empty();
    // Header v1: scale-to-fit, hoop 130x180, number of distinct block objects.
    i16le(&mut f, 1);
    i16le(&mut f, 1);
    i16le(&mut f, has_stitches as i64);
    if has_stitches {
        i16le(&mut f, 0xFFFF);
        i16le(&mut f, 0);
        // Version 1 places the design by a 130 x 180 hoop, its codes are PEC palette slots.
        let (width, height) = (right - left, bottom - top);
        let (hoop_w, hoop_h) = (1300.0, 1800.0);
        let place = BlockPlacement {
            bounds: [0; 4],
            translate: (
                350.0 + hoop_w / 2.0 - width / 2.0,
                100.0 + height + hoop_h / 2.0 - height / 2.0,
            ),
        };
        let chart = pec_palette();
        let thread = |i: usize| threads.get(i).copied().unwrap_or([0, 0, 0]);
        let code = |i: usize| nearest_index(thread(i), &chart).unwrap_or(1);
        write_pes_blocks(
            &mut f,
            cmds,
            (left, top, right, bottom),
            (cx, cy),
            &place,
            &code,
        );
    } else {
        i16le(&mut f, 0);
        i16le(&mut f, 0);
    }
    let pos = f.len() as u32;
    f[pec_ptr..pec_ptr + 4].copy_from_slice(&pos.to_le_bytes());
    write_pec(&mut f, name, cmds, threads);
    f
}

fn write_pes_string_16(f: &mut Vec<u8>, s: &str) {
    i16le(f, s.len() as i64);
    f.extend_from_slice(s.as_bytes());
}

/// Where the CSewSeg header puts the design: its box and its translation, in the
/// design page's units (both versions write the same stitches below them).
pub(super) struct BlockPlacement {
    /// Left, top, right, bottom, written twice; version 1 writes zeros.
    pub bounds: [i64; 4],
    pub translate: (f64, f64),
}

/// The CEmbOne and CSewSeg blocks. `code` gives the thread code of the design's
/// `i`th color block: a PEC palette slot in version 1, a PES thread index in
/// version 6. Returns how many color changes the color log holds.
pub(super) fn write_pes_blocks(
    f: &mut Vec<u8>,
    cmds: &[Cmd],
    (left, top, right, bottom): (f64, f64, f64, f64),
    (cx, cy): (f64, f64),
    place: &BlockPlacement,
    code: &dyn Fn(usize) -> usize,
) -> usize {
    write_pes_string_16(f, "CEmbOne");
    // CSewSeg header.
    let (width, height) = (right - left, bottom - top);
    for _ in 0..2 {
        for v in place.bounds {
            i16le(f, v);
        }
    }
    for v in [1.0, 0.0, 0.0, 1.0, place.translate.0, place.translate.1] {
        f32le(f, v);
    }
    i16le(f, 1);
    i16le(f, 0);
    i16le(f, 0);
    i16le(f, width as i64);
    i16le(f, height as i64);
    f.extend_from_slice(&[0; 8]);
    let sections_ptr = f.len();
    i16le(f, 0);
    i16le(f, 0xFFFF);
    i16le(f, 0); // more blocks follow

    write_pes_string_16(f, "CSewSeg");
    let (adjust_x, adjust_y) = (left + cx, bottom + cy);
    let mut color_index = 0usize;
    let mut color_code = code(color_index);
    color_index += 1;
    let (mut sx, mut sy) = (0.0, 0.0);
    let mut section = 0i64;
    let mut colorlog: Vec<(i64, usize)> = Vec::new();
    let mut prev_code: Option<usize> = None;
    let mut first = true;
    for block in command_blocks(cmds) {
        let (pts, flag): (Vec<(f64, f64)>, i64) = match block[0].op {
            Op::Jump => {
                let last = block.last().unwrap();
                (
                    vec![
                        (sx - adjust_x, sy - adjust_y),
                        (last.x - adjust_x, last.y - adjust_y),
                    ],
                    1,
                )
            }
            Op::ColorChange => {
                color_code = code(color_index);
                color_index += 1;
                continue;
            }
            Op::Stitch => {
                let pts = block
                    .iter()
                    .map(|c| {
                        (sx, sy) = (c.x, c.y);
                        (c.x - adjust_x, c.y - adjust_y)
                    })
                    .collect();
                (pts, 0)
            }
            _ => continue,
        };
        if !first {
            i16le(f, 0x8003); // section end
        }
        first = false;
        if prev_code != Some(color_code) {
            colorlog.push((section, color_code));
            prev_code = Some(color_code);
        }
        i16le(f, flag);
        i16le(f, color_code as i64);
        i16le(f, pts.len() as i64);
        for (x, y) in pts {
            i16le(f, x as i64);
            i16le(f, y as i64);
        }
        section += 1;
    }
    i16le(f, colorlog.len() as i64);
    for (s, c) in &colorlog {
        i16le(f, *s);
        i16le(f, *c as i64);
    }
    f[sections_ptr..sections_ptr + 2].copy_from_slice(&(section as u16).to_le_bytes());
    i16le(f, 0);
    i16le(f, 0); // no more blocks
    colorlog.len()
}

/// Consecutive runs of the same command (pyembroidery's `get_as_command_blocks`).
fn command_blocks(cmds: &[Cmd]) -> Vec<&[Cmd]> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..cmds.len() {
        if cmds[i].op != cmds[i - 1].op {
            out.push(&cmds[start..i]);
            start = i;
        }
    }
    if start < cmds.len() {
        out.push(&cmds[start..]);
    }
    out
}

pub fn write_pec(f: &mut Vec<u8>, name: &str, cmds: &[Cmd], threads: &[[u8; 3]]) {
    let b = stream_bounds(cmds);
    // Header.
    let short: String = name.chars().filter(|c| c.is_ascii()).take(8).collect();
    f.extend_from_slice(format!("LA:{short:<16}\r").as_bytes());
    f.extend_from_slice(&[0x20; 12]);
    f.extend_from_slice(&[0xFF, 0x00, 6, 38]);
    let indices = unique_palette(threads);
    if !indices.is_empty() {
        f.extend_from_slice(&[0x20; 12]);
        f.push((indices.len() - 1) as u8);
        f.extend(indices.iter().map(|&i| i as u8));
    } else {
        f.extend_from_slice(b"\x20\x20\x20\x20\x64\x20\x00\x20\x00\x20\x20\x20\xFF");
    }
    for _ in indices.len()..463 {
        f.push(0x20);
    }

    // Stitch block.
    let start = f.len();
    f.extend_from_slice(&[0, 0]);
    u24le(f, 0);
    f.extend_from_slice(&[0x31, 0xFF, 0xF0]);
    i16le(f, b.width().round() as i64);
    i16le(f, b.height().round() as i64);
    i16le(f, 0x1E0);
    i16le(f, 0x1B0);
    // Design box offset: where the box's top-left corner sits relative to
    // the stitch origin, as `0x9000 | -left` and `0x9000 | -top`. Brother
    // machines read these two words before the stitches. Without them they
    // take the first move for the box position and sew only the stitches
    // right of and below the stitch origin: the bottom-right quarter of a
    // centered design.
    let (left, top) = (b.min.x.round() as i64, b.min.y.round() as i64);
    pec_value(f, -left, true, 0x10);
    pec_value(f, -top, true, 0x10);
    pec_encode(f, cmds);
    let len = f.len() - start;
    f[start + 2..start + 5].copy_from_slice(&(len as u32).to_le_bytes()[..3]);

    // Thumbnails: the whole design, then one per color.
    let mut icon = PEC_ICON_BLANK;
    draw_scaled(
        &b,
        cmds.iter().filter(|c| c.op == Op::Stitch),
        &mut icon,
        4.0,
    );
    f.extend_from_slice(&icon);
    for block in color_blocks(cmds) {
        let mut icon = PEC_ICON_BLANK;
        draw_scaled(
            &b,
            block.iter().filter(|c| c.op == Op::Stitch),
            &mut icon,
            5.0,
        );
        f.extend_from_slice(&icon);
    }
}

fn color_blocks(cmds: &[Cmd]) -> Vec<&[Cmd]> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, c) in cmds.iter().enumerate() {
        if c.op == Op::ColorChange {
            out.push(&cmds[start..i]);
            start = i + 1;
        }
    }
    out.push(&cmds[start..]);
    out
}

/// Assign each distinct thread color its own PEC palette slot (no reuse),
/// then map every thread to its slot. Mirrors pyembroidery's `build_unique_palette`.
fn unique_palette(threads: &[[u8; 3]]) -> Vec<usize> {
    let mut palette = pec_palette();
    let mut chart: Vec<Option<[u8; 3]>> = vec![None; palette.len()];
    let mut seen: Vec<[u8; 3]> = Vec::new();
    for &t in threads {
        if seen.contains(&t) {
            continue;
        }
        seen.push(t);
        let Some(i) = nearest_index(t, &palette) else {
            break;
        };
        palette[i] = None;
        chart[i] = Some(t);
    }
    threads
        .iter()
        .map(|&t| nearest_index(t, &chart).unwrap_or(0))
        .collect()
}

fn draw_scaled<'a>(
    b: &Bounds,
    pts: impl Iterator<Item = &'a Cmd>,
    icon: &mut [u8; 228],
    buffer: f64,
) {
    let (w, h) = (b.width().max(1.0), b.height().max(1.0));
    let scale = ((48.0 - buffer) / w).min((38.0 - buffer) / h);
    let c = b.center();
    let (tx, ty) = (-c.x * scale + 24.0, -c.y * scale + 19.0);
    for p in pts {
        let x = (p.x * scale + tx).floor() as i64;
        let y = (p.y * scale + ty).floor() as i64;
        if (0..48).contains(&x) && (0..38).contains(&y) {
            icon[(y * 6 + x / 8) as usize] |= 1 << (x % 8);
        }
    }
}

fn pec_value(f: &mut Vec<u8>, v: i64, long: bool, flag: u16) {
    if !long && -64 < v && v < 63 {
        f.push((v & 0x7F) as u8);
    } else {
        let mut x = (v as u16) & 0x0FFF;
        x |= 0x8000;
        x |= flag << 8;
        f.extend_from_slice(&x.to_be_bytes());
    }
}

/// PEC stitch encoding (pyembroidery `pec_encode`).
fn pec_encode(f: &mut Vec<u8>, cmds: &[Cmd]) {
    const JUMP_CODE: u16 = 0x10;
    const TRIM_CODE: u16 = 0x20;
    let mut color_two = true;
    let mut jumping = true;
    let mut init = true;
    let (mut xx, mut yy) = (0i64, 0i64);
    for (i, c) in cmds.iter().enumerate() {
        let dx = c.x.round() as i64 - xx;
        let dy = c.y.round() as i64 - yy;
        xx += dx;
        yy += dy;
        match c.op {
            Op::Stitch => {
                if jumping {
                    if dx != 0 && dy != 0 {
                        pec_value(f, 0, false, 0);
                        pec_value(f, 0, false, 0);
                    }
                    jumping = false;
                }
                pec_value(f, dx, false, 0);
                pec_value(f, dy, false, 0);
            }
            Op::Jump => {
                jumping = true;
                let flag = if init { JUMP_CODE } else { TRIM_CODE };
                pec_value(f, dx, true, flag);
                pec_value(f, dy, true, flag);
            }
            Op::ColorChange => {
                if jumping {
                    pec_value(f, 0, false, 0);
                    pec_value(f, 0, false, 0);
                    jumping = false;
                }
                f.extend_from_slice(&[0xFE, 0xB0, if color_two { 2 } else { 1 }]);
                color_two = !color_two;
            }
            // PEC cuts on a move flagged as a cut (every jump but the first
            // is written so). A cut sewing goes on from, with no move
            // between (two objects that touch), is a move of nothing
            // flagged as a cut, or the machine would sew on uncut.
            Op::Trim => {
                if cmds.get(i + 1).is_some_and(|n| n.op == Op::Stitch) {
                    jumping = true;
                    pec_value(f, 0, true, TRIM_CODE);
                    pec_value(f, 0, true, TRIM_CODE);
                }
            }
            Op::End => {
                f.push(0xFF);
                break;
            }
        }
        init = false;
    }
}

/// Standard hoops, width and height in mm, smallest first: what a version 6
/// file names when the design's own hoop isn't known.
const STANDARD_HOOPS: [(f64, f64); 4] = [
    (100.0, 100.0),
    (130.0, 180.0),
    (160.0, 260.0),
    (200.0, 300.0),
];

/// PE-Design's design page: 200 x 200 mm, centred on (1000, 1000) in 0.1 mm,
/// whatever the hoop (PE-Design 6 keeps it for a 300 x 200 hoop too).
const PAGE_CENTRE: f64 = 1000.0;

/// The hoop a version 6 file names, in whole mm: `hoop` when given, otherwise
/// the smallest standard hoop that holds a `width` x `height` design (0.1 mm),
/// otherwise the design's own size rounded up to 10 mm.
fn hoop_for(hoop: Option<(f64, f64)>, width: f64, height: f64) -> (i64, i64) {
    let mm = |v: f64| v.round().clamp(1.0, 2000.0) as i64;
    if let Some((w, h)) =
        hoop.filter(|(w, h)| w.is_finite() && h.is_finite() && *w > 0.0 && *h > 0.0)
    {
        return (mm(w), mm(h));
    }
    let (w, h) = (width / 10.0, height / 10.0);
    STANDARD_HOOPS
        .iter()
        .find(|(hw, hh)| w <= *hw && h <= *hh)
        .map(|&(hw, hh)| (mm(hw), mm(hh)))
        .unwrap_or_else(|| (mm((w / 10.0).ceil() * 10.0), mm((h / 10.0).ceil() * 10.0)))
}

fn pes_string_8(f: &mut Vec<u8>, s: &str) {
    let s: String = s
        .chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .take(255)
        .collect();
    f.push(s.len() as u8);
    f.extend_from_slice(s.as_bytes());
}

/// A version 6 PES (PE-Design 6), the version PE-Design and Brother's machines
/// read the hoop from: version 1 can only say 100 x 100 or 130 x 180.
///
/// Laid out as PE-Design 6 writes its own files, checked field by field
/// against files from PE-Design 6, Wilcom, Premier+ and My Editor (EmbroidePy
/// samples, MIT). Where pyembroidery's version 6 writer differs from those
/// files, the files win: the thread codes in the sewing segments are indexes
/// into the PES thread list (not PEC palette slots), the design box is given
/// on the design page, the closing order list has one 8-byte entry per color
/// change, and the colors after the PEC block are red, green, blue.
pub fn pes_v6_from_stream(
    name: &str,
    cmds: &[Cmd],
    threads: &[[u8; 3]],
    hoop: Option<(f64, f64)>,
) -> Vec<u8> {
    let mut f: Vec<u8> = Vec::with_capacity(cmds.len() * 4 + 8192);
    f.extend_from_slice(b"#PES0060");
    let b = stream_bounds(cmds);
    let (cx, cy) = ((b.max.x + b.min.x) / 2.0, (b.max.y + b.min.y) / 2.0);
    let (left, top, right, bottom) = (b.min.x - cx, b.min.y - cy, b.max.x - cx, b.max.y - cy);
    let has_stitches = !cmds.is_empty();

    let pec_ptr = f.len();
    f.extend_from_slice(&[0; 4]);
    i16le(&mut f, 1); // 1 whatever the hoop, as PE-Design 6 writes it: the fields below name it
    f.extend_from_slice(b"01");
    pes_string_8(&mut f, name);
    for _ in 0..4 {
        pes_string_8(&mut f, ""); // category, author, keywords, comments
    }
    let (hoop_w, hoop_h) = hoop_for(hoop, right - left, bottom - top);
    // As PE-Design 6 writes them: optimize hoop changes, no custom page, the
    // hoop, no existing design area, a 200 x 200 page in 100 x 100 sections,
    // page colors, grid shown with axes and snap, a 5 mm grid, then two flags.
    for v in [
        1, 0, hoop_w, hoop_h, 0, 200, 200, 100, 100, 100, 7, 19, 1, 1, 1, 5, 1, 0,
    ] {
        i16le(&mut f, v);
    }
    f.push(0); // no picture
    for v in [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] {
        f32le(&mut f, v);
    }
    for _ in 0..3 {
        i16le(&mut f, 0); // programmable fills, motifs, feather patterns
    }
    // One entry per distinct thread; every color block points at one of them.
    let mut distinct: Vec<[u8; 3]> = Vec::new();
    let mut code_of = Vec::with_capacity(threads.len());
    for &t in threads {
        let i = distinct.iter().position(|&d| d == t).unwrap_or_else(|| {
            distinct.push(t);
            distinct.len() - 1
        });
        code_of.push(i);
    }
    let pec_slots = unique_palette(threads);
    i16le(&mut f, distinct.len() as i64);
    for (i, &[r, g, bl]) in distinct.iter().enumerate() {
        let slot = code_of
            .iter()
            .position(|&c| c == i)
            .map_or(0, |k| pec_slots[k]);
        pes_string_8(&mut f, &format!("{slot:03}"));
        f.extend_from_slice(&[r, g, bl, 0]);
        f.extend_from_slice(&0xAu32.to_le_bytes());
        pes_string_8(&mut f, ""); // description
        pes_string_8(&mut f, "PES"); // brand
        pes_string_8(&mut f, ""); // chart
    }
    i16le(&mut f, has_stitches as i64);
    if has_stitches {
        i16le(&mut f, 0xFFFF);
        i16le(&mut f, 0);
        // The box on the design page, rounded half up as PE-Design rounds it.
        let page = |v: f64| (PAGE_CENTRE + v + 0.5).floor() as i64;
        let place = BlockPlacement {
            bounds: [page(left), page(top), page(right), page(bottom)],
            translate: (PAGE_CENTRE + left, PAGE_CENTRE + bottom),
        };
        let code = |i: usize| code_of.get(i).copied().unwrap_or(0);
        let changes = write_pes_blocks(
            &mut f,
            cmds,
            (left, top, right, bottom),
            (cx, cy),
            &place,
            &code,
        );
        // The order the color changes are sewn in.
        f.extend_from_slice(&0u32.to_le_bytes());
        for i in 0..changes {
            f.extend_from_slice(&0u32.to_le_bytes());
            f.extend_from_slice(&(i as u32).to_le_bytes());
        }
    } else {
        i16le(&mut f, 0);
        i16le(&mut f, 0);
    }
    let pos = f.len() as u32;
    f[pec_ptr..pec_ptr + 4].copy_from_slice(&pos.to_le_bytes());
    write_pec(&mut f, name, cmds, threads);

    // After the PEC block: the PEC color list again, a blank 0x90-byte picture
    // per color block, and each color block's thread as red, green, blue.
    let listed = pec_slots.len().min(127);
    if listed > 0 {
        f.push((listed - 1) as u8);
        f.extend(pec_slots[..listed].iter().map(|&i| i as u8));
    }
    let used = if listed > 0 { listed + 1 } else { 0 };
    f.extend(std::iter::repeat_n(0x20, 128 - used));
    f.extend(std::iter::repeat_n(0, 0x90 * listed));
    for &[r, g, bl] in &threads[..listed] {
        f.extend_from_slice(&[r, g, bl]);
    }
    i16le(&mut f, 0);
    f
}

#[cfg(test)]
mod v6_tests {
    use super::*;
    use crate::design::{Block, Run};
    use crate::formats::read::read_stitch_file;
    use crate::geom::P;

    /// Red, blue, then red again: three color blocks, two threads.
    fn sample() -> Design {
        let run = |pts: &[(f64, f64)]| Run {
            pts: pts.iter().map(|&(x, y)| P::new(x, y)).collect(),
            trim_before: true,
        };
        let block = |color, pts: &[(f64, f64)]| Block {
            color,
            runs: vec![run(pts)],
        };
        Design {
            name: "Badge".into(),
            blocks: vec![
                block(
                    [237, 23, 31],
                    &[(-200.0, 0.0), (-150.0, 30.0), (-100.0, 0.0)],
                ),
                block(
                    [10, 85, 163],
                    &[(0.0, -300.0), (40.0, -260.0), (300.0, -300.0)],
                ),
                block([237, 23, 31], &[(50.0, 50.0), (80.0, 50.0), (80.0, 200.0)]),
            ],
            ..Design::default()
        }
    }

    fn u16_at(f: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([f[at], f[at + 1]])
    }
    fn u32_at(f: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(f[at..at + 4].try_into().unwrap())
    }
    fn hoop(opt: &ExportOptions) -> (u16, u16) {
        let f = write_pes_with(&sample(), opt);
        // Signature, PEC offset, hoop flag, "01", the name, four empty strings,
        // then optimize hoop changes and custom page before the hoop.
        let at = 8 + 4 + 2 + 2 + 1 + "Badge".len() + 4 + 4;
        (u16_at(&f, at), u16_at(&f, at + 2))
    }

    #[test]
    fn names_the_hoop_it_is_given() {
        let f = write_pes_with(&sample(), &ExportOptions::default());
        assert_eq!(&f[..8], b"#PES0060");
        assert_eq!(&f[14..16], b"01");
        assert_eq!(&f[16..22], b"\x05Badge");
        let with = |w, h| ExportOptions {
            hoop_mm: Some((w, h)),
            ..Default::default()
        };
        assert_eq!(hoop(&with(130.0, 180.0)), (130, 180));
        assert_eq!(hoop(&with(300.0, 200.0)), (300, 200));
        assert_eq!(hoop(&with(99.6, 160.2)), (100, 160));
        // The sample is 50 x 50 mm: the smallest standard hoop holds it.
        assert_eq!(hoop(&ExportOptions::default()), (100, 100));
        assert_eq!(hoop(&with(f64::NAN, 100.0)), (100, 100));
    }

    #[test]
    fn picks_the_smallest_standard_hoop_that_holds_the_design() {
        assert_eq!(hoop_for(None, 1000.0, 1000.0), (100, 100));
        assert_eq!(hoop_for(None, 1200.0, 1000.0), (130, 180));
        assert_eq!(hoop_for(None, 1500.0, 2500.0), (160, 260));
        assert_eq!(hoop_for(None, 1900.0, 2900.0), (200, 300));
        assert_eq!(hoop_for(None, 3400.0, 2010.0), (340, 210));
    }

    /// Machines sew from the PEC block: it is the version 1 file's, byte for
    /// byte, and every reader finds the same stitches in it.
    #[test]
    fn sews_exactly_what_version_1_sews() {
        let d = sample();
        let v6 = write_pes(&d);
        let cmds = stream(&d);
        let threads: Vec<[u8; 3]> = d.blocks.iter().map(|b| b.color).collect();
        let v1 = pes_from_stream(&d.name, &cmds, &threads);
        let (pec6, pec1) = (u32_at(&v6, 8) as usize, u32_at(&v1, 8) as usize);
        assert_eq!(&v6[pec6..pec6 + v1.len() - pec1], &v1[pec1..]);
        let (a, b) = (
            read_stitch_file(&v6, "pes").unwrap(),
            read_stitch_file(&v1, "pes").unwrap(),
        );
        assert_eq!(a.blocks.len(), 3);
        for (x, y) in a.blocks.iter().zip(&b.blocks) {
            assert_eq!(x.runs, y.runs);
            assert_eq!(x.color, y.color);
        }
    }

    /// The thread list holds each thread once; the sewing segments and the
    /// color log point into it, as PE-Design 6 writes them.
    #[test]
    fn segments_point_into_the_thread_list() {
        let f = write_pes(&sample());
        let mut at = 8 + 4 + 2 + 2 + 1 + "Badge".len() + 4 + 36 + 1 + 24 + 6;
        assert_eq!(u16_at(&f, at), 2, "two distinct threads");
        at += 2;
        let mut colors = Vec::new();
        for _ in 0..2 {
            let n = f[at] as usize;
            at += 1 + n;
            colors.push([f[at], f[at + 1], f[at + 2]]);
            assert_eq!(u32_at(&f, at + 4), 0xA);
            at += 8;
            for _ in 0..3 {
                at += 1 + f[at] as usize;
            }
        }
        assert_eq!(colors, [[237, 23, 31], [10, 85, 163]]);
        assert_eq!(u16_at(&f, at), 1, "one block object");
        let emb = f.windows(7).position(|w| w == b"CEmbOne").unwrap() + 7;
        // The box on the 200 x 200 mm page centred at (1000, 1000): the
        // sample spans x -200..300, y -300..200, so it is 500 x 500 around
        // its own middle.
        let bounds: Vec<u16> = (0..4).map(|i| u16_at(&f, emb + 2 * i)).collect();
        assert_eq!(bounds, [750, 750, 1250, 1250]);
        let seg = f.windows(7).position(|w| w == b"CSewSeg").unwrap() + 7;
        let sections = u16_at(&f, seg - 9 - 4 - 2) as usize;
        let (mut at, mut codes) = (seg, Vec::new());
        for s in 0..sections {
            codes.push(u16_at(&f, at + 2));
            at += 6 + 4 * u16_at(&f, at + 4) as usize;
            if s + 1 < sections {
                assert_eq!(u16_at(&f, at), 0x8003);
                at += 2;
            }
        }
        codes.dedup();
        assert_eq!(codes, [0, 1, 0]);
        let changes = u16_at(&f, at) as usize;
        let log: Vec<u16> = (0..changes)
            .map(|i| u16_at(&f, at + 2 + 4 * i + 2))
            .collect();
        assert_eq!(log, [0, 1, 0]);
        at += 2 + 4 * changes + 4;
        // The sewing order: a zero, then (0, i) for each color change.
        assert_eq!(u32_at(&f, at), 0);
        for i in 0..changes {
            assert_eq!(
                (u32_at(&f, at + 4 + 8 * i), u32_at(&f, at + 8 + 8 * i)),
                (0, i as u32)
            );
        }
        assert_eq!(
            at + 4 + 8 * changes,
            u32_at(&f, 8) as usize,
            "then the PEC block"
        );
    }

    /// After the PEC block: the PEC color list padded to 128 bytes, a blank
    /// picture per color block, each block's thread as red, green, blue, and
    /// two zero bytes.
    #[test]
    fn ends_with_the_color_list_and_the_real_colors() {
        let f = write_pes(&sample());
        let tail = 128 + 3 * 0x90 + 3 * 3 + 2;
        let t = &f[f.len() - tail..];
        assert_eq!(t[0], 2, "three color blocks");
        assert_eq!(t[1], t[3], "red twice");
        assert!(t[4..128].iter().all(|&b| b == 0x20));
        assert!(t[128..128 + 3 * 0x90].iter().all(|&b| b == 0));
        assert_eq!(
            &t[128 + 3 * 0x90..],
            &[237, 23, 31, 10, 85, 163, 237, 23, 31, 0, 0]
        );
    }

    #[test]
    fn an_empty_design_is_still_a_file() {
        let d = Design {
            name: "Empty".into(),
            ..Design::default()
        };
        let f = write_pes(&d);
        assert_eq!(&f[..8], b"#PES0060");
        assert!(read_stitch_file(&f, "pes").is_ok());
    }

    /// A version 6 file's fields, read the way PE-Design 6 lays them out.
    #[derive(Debug, PartialEq)]
    struct V6 {
        subversion: [u8; 2],
        strings: Vec<Vec<u8>>,
        page: Vec<u16>,
        /// Catalogue, description, brand, chart; and the color.
        threads: Vec<(Vec<Vec<u8>>, [u8; 3])>,
        bounds: Vec<u16>,
        translate: (f32, f32),
        sizes: Vec<u16>,
        /// The thread code of each section, and of each color log entry.
        codes: Vec<u16>,
        log: Vec<u16>,
        order: Vec<u8>,
        /// After the PEC block: the color list (128 bytes), and the colors.
        tail_list: Vec<u8>,
        tail_colors: Vec<u8>,
    }

    fn string8(f: &[u8], at: &mut usize) -> Vec<u8> {
        let n = f[*at] as usize;
        let s = f[*at + 1..*at + 1 + n].to_vec();
        *at += 1 + n;
        s
    }

    fn f32_at(f: &[u8], at: usize) -> f32 {
        f32::from_le_bytes(f[at..at + 4].try_into().unwrap())
    }

    fn parse(f: &[u8]) -> V6 {
        assert_eq!(&f[..8], b"#PES0060");
        let pec = u32_at(f, 8) as usize;
        assert_eq!(u16_at(f, 12), 1);
        let mut at = 16;
        let strings = (0..5).map(|_| string8(f, &mut at)).collect();
        let page = (0..18).map(|i| u16_at(f, at + 2 * i)).collect();
        at += 36;
        assert_eq!(f[at], 0, "no picture");
        at += 1;
        let affine: Vec<f32> = (0..6).map(|i| f32_at(f, at + 4 * i)).collect();
        assert_eq!(affine, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        at += 24;
        assert_eq!(
            (u16_at(f, at), u16_at(f, at + 2), u16_at(f, at + 4)),
            (0, 0, 0)
        );
        at += 6;
        let count = u16_at(f, at) as usize;
        at += 2;
        let mut threads = Vec::new();
        for _ in 0..count {
            let catalogue = string8(f, &mut at);
            let color = [f[at], f[at + 1], f[at + 2]];
            assert_eq!((f[at + 3], u32_at(f, at + 4)), (0, 0xA));
            at += 8;
            let mut strs = vec![catalogue];
            strs.extend((0..3).map(|_| string8(f, &mut at)));
            threads.push((strs, color));
        }
        assert_eq!(u16_at(f, at), 1, "one block object");
        assert_eq!(&f[at + 2..at + 15], b"\xff\xff\x00\x00\x07\x00CEmbOne");
        at += 15;
        let bounds: Vec<u16> = (0..8).map(|i| u16_at(f, at + 2 * i)).collect();
        assert_eq!(bounds[..4], bounds[4..], "the box, twice");
        at += 16;
        let affine: Vec<f32> = (0..6).map(|i| f32_at(f, at + 4 * i)).collect();
        assert_eq!(affine[..4], [1.0, 0.0, 0.0, 1.0]);
        at += 24;
        let sizes = (0..5).map(|i| u16_at(f, at + 2 * i)).collect();
        at += 10 + 8;
        let sections = u16_at(f, at) as usize;
        assert_eq!(&f[at + 2..at + 15], b"\xff\xff\x00\x00\x07\x00CSewSeg");
        at += 15;
        let mut codes = Vec::new();
        for s in 0..sections {
            codes.push(u16_at(f, at + 2));
            at += 6 + 4 * u16_at(f, at + 4) as usize;
            if s + 1 < sections {
                assert_eq!(u16_at(f, at), 0x8003);
                at += 2;
            }
        }
        let n = u16_at(f, at) as usize;
        let log = (0..n).map(|i| u16_at(f, at + 2 + 4 * i + 2)).collect();
        at += 2 + 4 * n;
        assert_eq!((u16_at(f, at), u16_at(f, at + 2)), (0, 0), "no more blocks");
        at += 4;
        let order = f[at..pec].to_vec();
        // The PEC block: header, stitches, then a picture per color and one more.
        let colors = f[pec + 48] as usize + 1;
        let stitches = pec + 512;
        let len = u32::from_le_bytes([f[stitches + 2], f[stitches + 3], f[stitches + 4], 0]);
        let end = stitches + len as usize + 228 * (colors + 1);
        let tail = &f[end..];
        assert_eq!(tail.len(), 128 + 0x90 * colors + 3 * colors + 2);
        assert_eq!(&tail[tail.len() - 2..], &[0, 0]);
        V6 {
            subversion: [f[14], f[15]],
            strings,
            page,
            threads,
            bounds: bounds[..4].to_vec(),
            translate: (affine[4], affine[5]),
            sizes,
            codes,
            log,
            order,
            tail_list: tail[..128].to_vec(),
            tail_colors: tail[128 + 0x90 * colors..tail.len() - 2].to_vec(),
        }
    }

    /// The fields PE-Design 6 writes for a 130 x 180 hoop.
    const PE_DESIGN_PAGE: [u16; 18] = [
        1, 0, 130, 180, 0, 200, 200, 100, 100, 100, 7, 19, 1, 1, 1, 5, 1, 0,
    ];

    #[test]
    fn writes_every_page_field_and_thread_string_as_pe_design() {
        let opt = ExportOptions {
            hoop_mm: Some((130.0, 180.0)),
            ..Default::default()
        };
        let d = sample();
        let v = parse(&write_pes_with(&d, &opt));
        assert_eq!(&v.subversion, b"01");
        assert_eq!(v.page, PE_DESIGN_PAGE);
        let empty: Vec<Vec<u8>> = vec![b"Badge".to_vec(), vec![], vec![], vec![], vec![]];
        assert_eq!(v.strings, empty);
        // Each thread names its PEC palette slot (as the PEC block's color
        // list has it), with no description, brand "PES" and no chart.
        let threads: Vec<[u8; 3]> = d.blocks.iter().map(|b| b.color).collect();
        let slots = unique_palette(&threads);
        assert_ne!(slots[0], slots[1]);
        for (k, (strs, _)) in v.threads.iter().enumerate() {
            let catalogue = format!("{:03}", slots[k]);
            assert_eq!(
                strs,
                &[catalogue.into_bytes(), vec![], b"PES".to_vec(), vec![]]
            );
        }
        assert_eq!(
            v.threads[0].0[0],
            format!("{:03}", v.tail_list[1]).into_bytes()
        );
    }

    /// A box of half units (a 947 x 969 design, as random1): the box on the
    /// page rounds half up as PE-Design does, and the translation puts the
    /// design's bottom-left corner on the page.
    #[test]
    fn places_a_half_unit_box_as_pe_design() {
        let d = Design {
            name: "Half".into(),
            blocks: vec![Block {
                color: [237, 23, 31],
                runs: vec![Run {
                    pts: vec![P::new(0.0, 0.0), P::new(947.0, 0.0), P::new(947.0, 969.0)],
                    trim_before: true,
                }],
            }],
            ..Design::default()
        };
        let v = parse(&write_pes(&d));
        // left = -473.5, top = -484.5, right = 473.5, bottom = 484.5.
        assert_eq!(v.bounds, [527, 516, 1474, 1485]);
        assert_eq!(v.translate, (526.5, 1484.5));
        assert_eq!(v.sizes, [1, 0, 0, 947, 969]);
    }

    /// PE-Design 6's own file (EmbroidePy samples, MIT; tests/data/pes),
    /// read and written again on its hoop: every field the layout defines is
    /// PE-Design's. Left out, as the write-up says: the name and thread
    /// strings (PE-Design writes Brother catalogue numbers) and the extra
    /// first section (the move from the origin, as version 1 writes it).
    #[test]
    fn rewrites_a_pe_design_6_file_with_pe_designs_fields() {
        let original = include_bytes!("../../tests/data/pes/random1-brother-v6.pes");
        let theirs = parse(original);
        let mut d = crate::formats::repair::check(original, "pes")
            .unwrap()
            .original;
        d.name.clear();
        let opt = ExportOptions {
            hoop_mm: Some((130.0, 180.0)),
            ..Default::default()
        };
        let ours = parse(&write_pes_with(&d, &opt));
        assert_eq!(theirs.page, PE_DESIGN_PAGE);
        assert_eq!(ours.subversion, theirs.subversion);
        assert_eq!(ours.strings, theirs.strings);
        assert_eq!(ours.page, theirs.page);
        let colors = |v: &V6| v.threads.iter().map(|t| t.1).collect::<Vec<_>>();
        assert_eq!(colors(&ours), colors(&theirs));
        assert_eq!(ours.bounds, theirs.bounds);
        assert_eq!(ours.translate, theirs.translate);
        assert_eq!(ours.sizes, theirs.sizes);
        let runs = |c: &[u16]| {
            let mut c = c.to_vec();
            c.dedup();
            c
        };
        assert_eq!(runs(&ours.codes), runs(&theirs.codes));
        assert_eq!(ours.log, theirs.log);
        assert_eq!(ours.order, theirs.order);
        assert_eq!(ours.tail_list, theirs.tail_list);
        assert_eq!(ours.tail_colors, theirs.tail_colors);
    }
}
