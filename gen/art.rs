// SPDX-License-Identifier: Apache-2.0

//! Draws the map as the game shows it, and the pictures of the units and
//! of the cursor.
//!
//! A pixel has one of four levels, from 0 (dark) to 3 (bright).

use crate::font::Font;
use crate::map::{center, Hex, Kind, Map, PlaceKind, Terrain, COLUMNS, ROWS};

pub const WIDTH: usize = 512;
pub const HEIGHT: usize = 256;
/// The map takes the pixels left of this column and above this row.
pub const MAP_RIGHT: i32 = 384;
pub const MAP_BOTTOM: i32 = 246;

/// A unit is a box of 16 by 12 pixels around the center of its hex.
pub const UNIT_W: usize = 16;
pub const UNIT_H: usize = 12;
/// The cursor is a picture of 32 by 21 pixels around the center.
pub const CURSOR_W: usize = 32;
pub const CURSOR_H: usize = 21;

#[derive(Clone)]
pub struct Screen {
    pub px: Vec<u8>,
    /// Drawing stops at these edges.
    pub clip: (i32, i32, i32, i32),
}

impl Default for Screen {
    fn default() -> Self {
        Screen {
            px: vec![0; WIDTH * HEIGHT],
            clip: (0, 0, WIDTH as i32, HEIGHT as i32),
        }
    }
}

impl Screen {
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return 0;
        }
        self.px[y as usize * WIDTH + x as usize]
    }

    pub fn set(&mut self, x: i32, y: i32, level: u8) {
        let (x0, y0, x1, y1) = self.clip;
        if x >= x0 && y >= y0 && x < x1 && y < y1 {
            self.px[y as usize * WIDTH + x as usize] = level;
        }
    }

    /// A line from a to b, drawn with a brush of w by h pixels. With `dots`
    /// only every third point is drawn.
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), brush: (i32, i32), level: u8, dots: bool) {
        let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
        let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
        let (mut x, mut y, mut err) = (a.0, a.1, dx + dy);
        let mut n = 0;
        loop {
            if !dots || n % 3 == 0 {
                for j in 0..brush.1 {
                    for i in 0..brush.0 {
                        self.set(x + i - brush.0 / 2, y + j - brush.1 / 2, level);
                    }
                }
            }
            n += 1;
            if x == b.0 && y == b.1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// A text, with its top left at `at` and `step` pixels from one letter
    /// to the next.
    pub fn text(&mut self, font: &Font, at: (i32, i32), step: (i32, i32), text: &str, level: u8) {
        let (x, y) = at;
        for (k, ch) in text.chars().enumerate() {
            let rows = font
                .rows(ch)
                .unwrap_or_else(|| panic!("the font has no {ch:?}"));
            let (ox, oy) = (x + k as i32 * step.0, y + k as i32 * step.1);
            for (j, bits) in rows.iter().enumerate() {
                for i in 0..8 {
                    if bits & (0x80 >> i) != 0 {
                        self.set(ox + i, oy + j as i32, level);
                    }
                }
            }
        }
    }

    /// The bytes of video memory, column by column: 128 columns of 4 pixels
    /// and 256 rows. The leftmost pixel of a byte is in its lowest bits.
    pub fn video(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(WIDTH * HEIGHT / 4);
        for col in 0..WIDTH / 4 {
            for row in 0..HEIGHT {
                out.push(self.byte(col, row));
            }
        }
        out
    }

    pub fn byte(&self, col: usize, row: usize) -> u8 {
        (0..4).fold(0, |a, p| a | self.px[row * WIDTH + col * 4 + p] << (2 * p))
    }
}

/// A number from 0 to n - 1 that depends only on a hex and k, for placing
/// the spots of a plain.
fn scatter((c, r): Hex, k: u32, n: u32) -> i32 {
    let mut v = (c as u32 * 31 + r as u32 * 17 + k * 7 + 3).wrapping_mul(2_654_435_761);
    v ^= v >> 13;
    (v % n) as i32
}

impl Screen {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, level: u8) {
        for j in 0..h {
            for i in 0..w {
                self.set(x + i, y + j, level);
            }
        }
    }

    /// The edge of a rectangle, with vertical sides 2 pixels wide.
    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, level: u8) {
        for i in 0..w {
            self.set(x + i, y, level);
            self.set(x + i, y + h - 1, level);
        }
        for j in 0..h {
            for k in 0..2 {
                self.set(x + k, y + j, level);
                self.set(x + w - 1 - k, y + j, level);
            }
        }
    }

    fn segment(&mut self, a: (i32, i32), b: (i32, i32), level: u8) {
        self.line(a, b, (1, 1), level, false);
    }
}

fn plain(s: &mut Screen, h: Hex, (x, y): (i32, i32)) {
    for k in 0..4 {
        let (sx, sy) = (x - 9 + scatter(h, k, 18), y - 4 + scatter(h, k + 11, 10));
        s.set(sx, sy, 1);
        s.set(sx + 1, sy, 1);
    }
}

fn wood(s: &mut Screen, (x, y): (i32, i32)) {
    for (dx, dy) in [(-7, -2), (0, -4), (6, -1), (-2, 3), (5, 4)] {
        for k in 0..2 {
            let level = if k == 0 { 2 } else { 1 };
            s.segment(
                (x + dx - k, y + dy - 2 + k),
                (x + dx + k + 1, y + dy - 2 + k),
                level,
            );
        }
        s.set(x + dx, y + dy + 1, 1);
    }
}

fn hill(s: &mut Screen, (x, y): (i32, i32)) {
    for (dx, dy) in [(-7, 0), (3, -3), (2, 4)] {
        for k in -5..5 {
            let lift = (2.2 * (k as f64 / 5.0 * 1.5).cos()).round() as i32;
            s.set(x + dx + k, y + dy - lift, if k < 1 { 2 } else { 1 });
        }
        s.set(x + dx + 1, y + dy, 1);
        s.set(x + dx + 3, y + dy + 1, 1);
    }
}

fn mountain(s: &mut Screen, (x, y): (i32, i32)) {
    for (dx, dy, h) in [(-5, 2, 6), (5, 4, 7)] {
        for k in 0..h {
            // The lit left slope, and the shaded right one.
            s.segment(
                (x + dx - k, y + dy - h + k),
                (x + dx - k + 1, y + dy - h + k),
                3,
            );
            for m in 0..k {
                s.set(
                    x + dx + m,
                    y + dy - h + k,
                    if (m + k) % 2 == 0 { 2 } else { 1 },
                );
            }
        }
    }
}

fn town(s: &mut Screen, (x, y): (i32, i32)) {
    for (dx, dy, w, h) in [(-9, -1, 6, 5), (-2, -3, 5, 7), (4, 0, 6, 4)] {
        s.rect(x + dx, y + dy, w, h, 0);
        if h > 4 {
            s.frame(x + dx, y + dy, w, h, 3);
        } else {
            s.rect(x + dx, y + dy, w, h, 3);
        }
        s.set(x + dx + 2, y + dy - 1, 3);
    }
}

fn terrain_marks(s: &mut Screen, m: &Map, h: Hex) {
    let c = center(h);
    match m.terrain(h) {
        // Land outside of the game is drawn as a plain, as it is seen.
        Terrain::Plain | Terrain::Outside => plain(s, h, c),
        Terrain::Forest => wood(s, c),
        Terrain::Hill => hill(s, c),
        Terrain::Mountain => mountain(s, c),
        // Towns come later, over the roads that lead into them.
        Terrain::Town => {}
    }
}

/// The half width of a river, in pixels across.
fn river_width(name: &str) -> f64 {
    match name {
        "drina" => 4.5,
        "sava" => 5.5,
        "jadar" => 1.3,
        _ => 1.1,
    }
}

/// The distance of a point from a segment, with rows counted one and a
/// half times, as they look on the monitor.
fn distance(p: (f64, f64), a: (i32, i32), b: (i32, i32)) -> f64 {
    let scale = |(x, y): (i32, i32)| (x as f64, y as f64 * 1.5);
    let (a, b, p) = (scale(a), scale(b), (p.0, p.1 * 1.5));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx * dx + dy * dy;
    let t = if len == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len).clamp(0.0, 1.0)
    };
    let (qx, qy) = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - qx).powi(2) + (p.1 - qy).powi(2)).sqrt()
}

/// A river as a band: a big one has a pattern inside, a small one is a
/// plain line. With `edge` only the dark edge of a big river is drawn.
fn river(s: &mut Screen, r: &crate::map::River, edge: bool) {
    let w = river_width(&r.name);
    let reach = if edge { w + 1.6 } else { w };
    for y in 0..MAP_BOTTOM {
        for x in 0..MAP_RIGHT {
            let d = r
                .points
                .windows(2)
                .map(|seg| distance((x as f64, y as f64), seg[0], seg[1]))
                .fold(f64::MAX, f64::min);
            if d >= reach {
                continue;
            }
            let level = if edge {
                0
            } else if r.big && (x / 3 + y) % 3 == 0 {
                1
            } else {
                2
            };
            s.set(x, y, level);
        }
    }
}

/// A name with a dark edge one pixel wide, so that it stands out on any
/// ground.
fn name(s: &mut Screen, font: &Font, at: (i32, i32), step: (i32, i32), text: &str, level: u8) {
    for (dx, dy) in [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ] {
        s.text(font, (at.0 + dx, at.1 + dy), step, text, 0);
    }
    s.text(font, at, step, text, level);
}

/// The map without units: terrain, rivers, crossings, roads, names, and
/// the frames of the side panel and the line of messages.
pub fn background(m: &Map, font: &Font) -> Screen {
    let mut s = Screen {
        clip: (0, 0, MAP_RIGHT, MAP_BOTTOM),
        ..Screen::default()
    };
    for r in 0..ROWS {
        for c in 0..COLUMNS {
            terrain_marks(&mut s, m, (c, r));
        }
    }
    // The dark edges of the big rivers first, so that they do not cut the
    // water where rivers meet.
    for r in m.rivers.iter().filter(|r| r.big) {
        river(&mut s, r, true);
    }
    for r in m.rivers.iter().filter(|r| !r.big) {
        river(&mut s, r, false);
    }
    for r in m.rivers.iter().filter(|r| r.big) {
        river(&mut s, r, false);
    }
    for road in &m.roads {
        for w in road.windows(2) {
            s.line(center(w[0]), center(w[1]), (1, 1), 2, true);
        }
    }
    // A bridge: a bright bar from bank to bank, over the road.
    for &(a, b) in &m.crossings {
        let (pa, pb) = (center(a), center(b));
        let mid = ((pa.0 + pb.0) / 2, (pa.1 + pb.1) / 2);
        let (dx, dy) = ((pb.0 - pa.0) / 3, (pb.1 - pa.1) / 3);
        s.line(
            (mid.0 - dx, mid.1 - dy),
            (mid.0 + dx, mid.1 + dy),
            (2, 2),
            3,
            false,
        );
    }
    // Towns over the roads that lead into them.
    for h in m.hexes().filter(|&h| m.terrain(h) == Terrain::Town) {
        town(&mut s, center(h));
    }
    for l in &m.labels {
        let step = if l.down {
            (0, l.spacing)
        } else {
            (l.spacing, 0)
        };
        name(&mut s, font, (l.x, l.y), step, &l.text, 2);
    }
    for p in m.places.iter().filter(|p| p.kind == PlaceKind::Town) {
        let (cx, cy) = center(p.hex);
        let w = p.name.chars().count() as i32 * 8;
        name(&mut s, font, (cx - w / 2, cy + 7), (8, 0), &p.name, 3);
    }
    s.clip = (0, 0, WIDTH as i32, HEIGHT as i32);
    s.line(
        (MAP_RIGHT + 1, 0),
        (MAP_RIGHT + 1, MAP_BOTTOM - 1),
        (1, 1),
        3,
        false,
    );
    s.line(
        (0, MAP_BOTTOM),
        (WIDTH as i32 - 1, MAP_BOTTOM),
        (1, 1),
        3,
        false,
    );
    for y in PANEL_LINES {
        s.line((MAP_RIGHT + 4, y), (WIDTH as i32 - 4, y), (1, 1), 2, false);
    }
    s
}

/// The rows of the lines that divide the side panel.
pub const PANEL_LINES: [i32; 2] = [26, 56];

const INFANTRY: &[&str] = &[
    "  x    x    ",
    " xxx  xxx   ",
    "x x xx x x  ",
    "  x    x    ",
    " x x  x x   ",
    " x x  x x   ",
    "x  x x  x   ",
    "            ",
];
const CAVALRY: &[&str] = &[
    "      x     ",
    "     xxx    ",
    " x   xx     ",
    "xxxxxxxxx   ",
    " xxxxxxxx   ",
    " x x   x x  ",
    " x x   x x  ",
    "            ",
];
const GUNS: &[&str] = &[
    "            ",
    "        xx  ",
    "      xx    ",
    "    xxx     ",
    "  xxxxx     ",
    " x x  x x   ",
    "x  x x   x  ",
    " xx   xx    ",
];

/// The picture of a unit, 16 by 12 pixels: a Serbian unit is bright with a
/// dark figure, and an Austro-Hungarian one dark with a bright frame and
/// figure.
pub fn unit_picture(serbian: bool, kind: Kind) -> Screen {
    let mut s = Screen::default();
    let (fill, frame, figure) = if serbian { (3, 3, 0) } else { (1, 3, 3) };
    for y in 0..UNIT_H as i32 {
        for x in 0..UNIT_W as i32 {
            let edge = x == 0 || y == 0 || x == UNIT_W as i32 - 1 || y == UNIT_H as i32 - 1;
            s.set(x, y, if edge { frame } else { fill });
        }
    }
    let pic = match kind {
        Kind::Infantry => INFANTRY,
        Kind::Cavalry => CAVALRY,
        Kind::Guns => GUNS,
    };
    for (j, row) in pic.iter().enumerate() {
        for (i, c) in row.chars().enumerate() {
            if c == 'x' {
                s.set(2 + i as i32, 2 + j as i32, figure);
            }
        }
    }
    s
}

/// The cursor: the outline of a hex, bright, 32 by 21 pixels with the
/// center of the hex at (16, 10).
pub fn cursor_picture() -> Screen {
    let mut s = Screen::default();
    let c = (16, 10);
    let corners = [
        (0, -9),
        (12, -5),
        (12, 5),
        (0, 9),
        (-12, 5),
        (-12, -5),
        (0, -9),
    ];
    for w in corners.windows(2) {
        let a = (c.0 + w[0].0, c.1 + w[0].1);
        let b = (c.0 + w[1].0, c.1 + w[1].1);
        s.line(a, b, (2, 1), 3, false);
    }
    s
}

/// The bytes of a picture in the top left corner of a screen, column by
/// column.
pub fn picture_bytes(s: &Screen, w: usize, h: usize) -> Vec<u8> {
    (0..w / 4)
        .flat_map(|col| (0..h).map(move |row| s.byte(col, row)))
        .collect()
}

/// Puts a picture on a screen, for the preview: level 0 of a cursor is
/// see-through, as the game ORs it.
pub fn stamp(s: &mut Screen, pic: &Screen, x: i32, y: i32, w: usize, h: usize, or: bool) {
    for j in 0..h as i32 {
        for i in 0..w as i32 {
            let v = pic.get(i, j);
            if !or || v != 0 {
                let old = s.get(x + i, y + j);
                s.set(x + i, y + j, if or { old | v } else { v });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    fn parts() -> (Map, Font) {
        (
            Map::parse(include_str!("../data/map.txt")).unwrap(),
            Font::parse(include_str!("../data/font.txt")).unwrap(),
        )
    }

    #[test]
    fn units_and_the_cursor_fit_on_whole_bytes() {
        let (m, _) = parts();
        for h in m.hexes() {
            let (x, _) = center(h);
            assert_eq!((x - UNIT_W as i32 / 2) % 4, 0, "{h:?}");
            assert_eq!((x - CURSOR_W as i32 / 2) % 4, 0, "{h:?}");
        }
    }

    #[test]
    fn the_map_stays_left_of_the_panel_and_above_the_messages() {
        let (m, f) = parts();
        let s = background(&m, &f);
        for y in 0..MAP_BOTTOM {
            assert_eq!(s.get(MAP_RIGHT, y), 0);
        }
        for x in 0..WIDTH as i32 {
            for y in MAP_BOTTOM + 1..HEIGHT as i32 {
                assert_eq!(s.get(x, y), 0, "{x},{y}");
            }
        }
        // Each kind of terrain left some marks.
        assert!(s.px.iter().filter(|&&p| p != 0).count() > 5000);
    }

    #[test]
    fn the_big_rivers_are_patterned_bands_and_towns_are_bright() {
        let (m, f) = parts();
        let s = &background(&m, &f);
        // A point on the Drina, away from names: water on it and next to
        // it, in both levels of the pattern.
        let levels: std::collections::HashSet<u8> = (-3..=3)
            .flat_map(|dx| (-2..=2).map(move |dy| (dx, dy)))
            .map(|(dx, dy)| s.get(58 + dx, 163 + dy))
            .collect();
        assert!(levels.contains(&1) && levels.contains(&2), "{levels:?}");
        // The houses of Šabac are bright.
        let (x, y) = center((12, 4));
        let bright = (-9..10)
            .flat_map(|dx| (-4..5).map(move |dy| (dx, dy)))
            .filter(|&(dx, dy)| s.get(x + dx, y + dy) == 3)
            .count();
        assert!(bright > 30, "{bright} bright pixels in Šabac");
        // A mountain of Krupanj has a lit and a shaded slope.
        let (x, y) = center((3, 16));
        let lv: std::collections::HashSet<u8> = (-12..12)
            .flat_map(|dx| (-6..6).map(move |dy| s.get(x + dx, y + dy)))
            .collect();
        assert!(
            lv.contains(&3) && lv.contains(&2) && lv.contains(&1),
            "{lv:?}"
        );
    }

    #[test]
    fn units_of_the_two_sides_look_different() {
        let a = picture_bytes(&unit_picture(true, Kind::Infantry), UNIT_W, UNIT_H);
        let b = picture_bytes(&unit_picture(false, Kind::Infantry), UNIT_W, UNIT_H);
        assert_eq!(a.len(), 4 * 12);
        assert_ne!(a, b);
        assert_eq!(a[0], 0xff, "a Serbian unit is bright");
        assert_eq!(
            b[1], 0x57,
            "the frame of an Austro-Hungarian unit is bright, and its inside dark"
        );
    }
}
