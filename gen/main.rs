// SPDX-License-Identifier: Apache-2.0

//! Makes the data of the game from `data/map.txt` and `data/font.txt`.
//!
//! ```text
//! gen MAP FONT VERSION DATA.c DATA.h IMAGE.bin
//! gen --preview MAP FONT OUT.pgm
//! ```
//!
//! DATA.c and DATA.h hold the map, the units, the places, the texts, the
//! letters and the pictures, for the game and for the tests of its rules.
//! IMAGE.bin holds the picture of the map as the video memory takes it:
//! 128 columns of 4 pixels, each of 256 rows. The diskette carries it, and
//! the boot sector copies it to the screen.
//! The preview is the first screen, with the units, as a grey picture in
//! which a pixel is two wide and three high.

mod art;
mod font;
mod map;

use art::{Screen, CURSOR_H, CURSOR_W, UNIT_H, UNIT_W};
use font::{wrap, Font, END};
use map::{center, Kind, Map, Terrain, COLUMNS, ROWS};
use std::fmt::Write as _;
use std::process::ExitCode;

/// The texts of the screens, in the order of their numbers.
const TEXTS: &[(&str, &str)] = &[
    ("T_MONTH", "АВГУСТ"),
    ("T_MORNING", "ПРЕ ПОДНЕ"),
    ("T_AFTERNOON", "ПОСЛЕ ПОДНЕ"),
    ("T_NIGHT", "НОЋ"),
    ("T_PLAIN", "РАВНИЦА"),
    ("T_FOREST", "ШУМА"),
    ("T_HILL", "БРДО"),
    ("T_MOUNTAIN", "ПЛАНИНА"),
    ("T_TOWN", "ВАРОШ"),
    ("T_SERBIA", "СРБИЈА"),
    ("T_AUSTRIA", "АУСТРОУГАРСКА"),
    ("T_STRENGTH", "СНАГА"),
    ("T_GUNS", "ТОПОВИ"),
    ("T_MORALE", "МОРАЛ"),
    ("T_REST", "ОДМОР"),
    ("T_AMMUNITION", "МУНИЦИЈА"),
    ("T_POINTS", "ПОЕНА"),
    (
        "T_HELP",
        "СТРЕЛИЦЕ: ОКВИР  M U O: НАРЕЂЕЊА  K: КРАЈ ПОТЕЗА  ?: ПОМОЋ",
    ),
    ("T_HELP_TITLE", "ПОМОЋ"),
    ("T_HELP_MOVE", "ОКВИР ПО КАРТИ:"),
    ("T_HELP_KEYPAD", "7 8 9\n4   6\n1 2 3"),
    ("T_HELP_LETTERS", "Q W E\nA   D\nZ X C"),
    ("T_HELP_OR", "ИЛИ"),
    (
        "T_HELP_ROWS",
        "8 2 W X: ДВА\nРЕДА ГОРЕ/ДОЛЕ\nСТРЕЛИЦЕ: ЈЕДАН",
    ),
    ("T_HELP_KEY", "? ИЛИ H: ПОМОЋ"),
    (
        "T_HELP_ORDERS",
        "M МАРШ\nU УКОПАЈ СЕ\nO ОДМОР\nK КРАЈ ПОТЕЗА\nРАЗМАК: СЛЕДЕЋА\nЈЕДИНИЦА",
    ),
    ("T_MARCH", "МАРШ"),
    ("T_DIG", "УКОПАЈ СЕ"),
    ("T_REST_ORDER", "ОДМОР"),
    ("T_END", "КРАЈ ПОТЕЗА"),
    ("T_ORDERED", "НАРЕЂЕЊЕ ДАТО"),
    ("T_DUG", "УКОПАНА"),
    ("T_MOVES", "НА ПОТЕЗУ"),
    ("T_WAY", "ПУТ"),
    ("T_OF", "ОД"),
    (
        "T_MSG_MARCH",
        "МАРШ: ОКВИРОМ ИЗАБЕРИ ТАЧКУ.  ENTER ИДЕ, ESC ОДУСТАЈЕ",
    ),
    ("T_MSG_NO_WAY", "ТАМО НЕ МОЖЕ ДА СТИГНЕ У ОВОМ ПОТЕЗУ"),
    ("T_MSG_NOT_YOURS", "ИЗАБЕРИ СВОЈУ ЈЕДИНИЦУ. РАЗМАК: СЛЕДЕЋА"),
    ("T_MSG_ORDERED", "ОВА ЈЕДИНИЦА ЈЕ ВЕЋ ДОБИЛА НАРЕЂЕЊЕ"),
    ("T_MSG_ALL", "СВЕ ЈЕДИНИЦЕ ИМАЈУ НАРЕЂЕЊЕ.  K: КРАЈ ПОТЕЗА"),
    ("T_MSG_END", "КРАЈ ПОТЕЗА?  K ПОТВРЂУЈЕ, ESC ОДУСТАЈЕ"),
    ("T_MSG_SERBIA", "НА ПОТЕЗУ ЈЕ СРБИЈА"),
    ("T_MSG_AUSTRIA", "НА ПОТЕЗУ ЈЕ АУСТРОУГАРСКА"),
    ("T_MSG_WON_SERBIA", "КРАЈ БИТКЕ. ПОБЕДИЛА ЈЕ СРБИЈА"),
    ("T_MSG_WON_AUSTRIA", "КРАЈ БИТКЕ. ПОБЕДИЛА ЈЕ АУСТРОУГАРСКА"),
    ("T_MSG_DRAW", "КРАЈ БИТКЕ. НЕРЕШЕНО"),
];

/// Characters in a line of the side panel, and in the line of messages.
const PANEL_CHARS: usize = 15;
#[cfg(test)]
const MESSAGE_CHARS: usize = 64;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match run(&args[1..]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gen: {e}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

fn write(path: &str, data: impl AsRef<[u8]>) -> Result<(), String> {
    std::fs::write(path, data).map_err(|e| format!("{path}: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [flag, m, f, out] if flag == "--preview" => {
            let (map, font) = (Map::parse(&read(m)?)?, Font::parse(&read(f)?)?);
            write(out, pgm(&preview(&map, &font)))
        }
        [m, f, v, c, h, s] => {
            let (map, font) = (Map::parse(&read(m)?)?, Font::parse(&read(f)?)?);
            map.check()?;
            let (c_text, h_text) = data(&map, &font, &read(v)?)?;
            write(c, c_text)?;
            write(h, h_text)?;
            write(s, art::background(&map, &font).video())
        }
        _ => Err(
            "usage: gen MAP FONT VERSION DATA.c DATA.h IMAGE.bin, or gen --preview MAP FONT OUT.pgm".into(),
        ),
    }
}

fn terrain_code(t: Terrain) -> u8 {
    match t {
        Terrain::Plain => 0,
        Terrain::Forest => 1,
        Terrain::Hill => 2,
        Terrain::Mountain => 3,
        Terrain::Town => 4,
        Terrain::Outside => 5,
    }
}

fn kind_code(k: Kind) -> u8 {
    match k {
        Kind::Infantry => 0,
        Kind::Cavalry => 1,
        Kind::Guns => 2,
    }
}

fn bytes(out: &mut String, data: &[u8]) {
    for (i, chunk) in data.chunks(16).enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str("    ");
        for b in chunk {
            let _ = write!(out, "{b}, ");
        }
    }
}

fn grid(out: &mut String, name: &str, f: impl Fn((usize, usize)) -> u8) {
    let _ = writeln!(out, "const uint8_t {name}[NROW][NCOL] = {{");
    for r in 0..ROWS {
        out.push_str("    {");
        for c in 0..COLUMNS {
            let _ = write!(out, "{}, ", f((c, r)));
        }
        out.push_str("},\n");
    }
    out.push_str("};\n\n");
}

/// What the help says about the version. Only a release has one.
fn version_text(version: &str) -> Result<String, String> {
    let text = match version {
        "" => "ПРОБНА ВЕРЗИЈА".into(),
        v => format!("ВЕРЗИЈА {v}"),
    };
    if text.chars().count() > PANEL_CHARS {
        return Err(format!("{text:?} does not fit the panel"));
    }
    Ok(text)
}

/// The C source and header of the data.
fn data(m: &Map, font: &Font, version: &str) -> Result<(String, String), String> {
    let mut texts: Vec<Vec<u8>> = Vec::new();
    let version = version_text(version)?;
    let named: Vec<_> = TEXTS
        .iter()
        .copied()
        .chain([("T_VERSION", version.as_str())])
        .collect();
    for (_, t) in &named {
        texts.push(font.encode(t)?);
    }
    let unit_text = texts.len();
    for u in &m.units {
        texts.push(font.encode(&wrap(&u.name, PANEL_CHARS).join("\n"))?);
    }
    let place_text = texts.len();
    for p in &m.places {
        texts.push(font.encode(&p.name)?);
    }
    // 255 is NONE for the rules.
    if texts.len() > 255 || m.units.len() >= 255 || m.places.len() >= 255 {
        return Err("too many texts, units or places".into());
    }

    let mut h = String::new();
    h.push_str("/* SPDX-License-Identifier: Apache-2.0 */\n/* Made by //gen from data/map.txt and data/font.txt. Do not edit. */\n\n");
    h.push_str("#ifndef DATA_H\n#define DATA_H\n\n#include <stdint.h>\n\n");
    let _ = writeln!(h, "#define NCOL {COLUMNS}\n#define NROW {ROWS}");
    let _ = writeln!(
        h,
        "#define NUNIT {}\n#define NPLACE {}\n#define NTEXT {}",
        m.units.len(),
        m.places.len(),
        texts.len()
    );
    let _ = writeln!(h, "#define NGLYPH {}", font.glyphs.len());
    for (ch, name) in [('0', "G_0"), (' ', "G_SPACE"), ('.', "G_DOT")] {
        let _ = writeln!(
            h,
            "#define {name} {}",
            font.code(ch).ok_or(format!("the font has no {ch:?}"))?
        );
    }
    let _ = writeln!(
        h,
        "#define G_END {END}\n#define G_NEWLINE {}",
        font::NEWLINE
    );
    for (i, (name, _)) in named.iter().enumerate() {
        let _ = writeln!(h, "#define {name} {i}");
    }
    let _ = writeln!(
        h,
        "#define T_UNIT {unit_text}\n#define T_PLACE {place_text}"
    );
    let _ = writeln!(h, "#define UNIT_W {UNIT_W}\n#define UNIT_H {UNIT_H}\n#define CURSOR_W {CURSOR_W}\n#define CURSOR_H {CURSOR_H}");
    let _ = writeln!(
        h,
        "#define MAP_RIGHT {}\n#define MAP_BOTTOM {}",
        art::MAP_RIGHT,
        art::MAP_BOTTOM
    );
    h.push_str(
        "\n/* Terrain. */\nenum { TR_PLAIN, TR_FOREST, TR_HILL, TR_MOUNTAIN, TR_TOWN, TR_OUTSIDE };\n\
         /* Kinds of units. */\nenum { K_INFANTRY, K_CAVALRY, K_GUNS };\n\
         /* Sides. */\nenum { SIDE_SERBIA, SIDE_AUSTRIA };\n\
         /* Kinds of places. */\nenum { PL_TOWN, PL_HEIGHT };\n\n\
         /* A unit as the game begins. `when` is the turn in which it comes:\n   \
         0 is the morning of day 1, 1 its afternoon, 2 its night, 3 the\n   \
         morning of day 2. */\n\
         typedef struct {\n    uint8_t side, kind, col, row, when;\n    \
         uint8_t strength, guns, morale, rest, ammunition, name;\n} unit_info_t;\n\n\
         typedef struct {\n    uint8_t kind, col, row, points, side, name;\n} place_t;\n\n\
         /* Each hex: its terrain, and masks of its six edges, bit 0 east and\n   \
         then counterclockwise: roads, small rivers, big rivers, crossings. */\n\
         extern const uint8_t terrain[NROW][NCOL];\n\
         extern const uint8_t roads[NROW][NCOL];\n\
         extern const uint8_t small_rivers[NROW][NCOL];\n\
         extern const uint8_t big_rivers[NROW][NCOL];\n\
         extern const uint8_t crossings[NROW][NCOL];\n\
         extern const unit_info_t unit_info[NUNIT];\n\
         extern const place_t places[NPLACE];\n\
         /* Texts as letter codes, ending with G_END; G_NEWLINE breaks a line. */\n\
         extern const uint8_t *const texts[NTEXT];\n\
         /* The letters, 8 rows each, the leftmost pixel in bit 7. */\n\
         extern const uint8_t glyphs[NGLYPH][8];\n\
         /* The units as video bytes, column by column: [side * 3 + kind]. */\n\
         extern const uint8_t unit_pictures[6][UNIT_W / 4 * UNIT_H];\n\
         /* The cursor as video bytes, column by column. */\n\
         extern const uint8_t cursor_picture[CURSOR_W / 4 * CURSOR_H];\n\n#endif\n",
    );

    let mut c = String::new();
    c.push_str("/* SPDX-License-Identifier: Apache-2.0 */\n/* Made by //gen from data/map.txt and data/font.txt. Do not edit. */\n\n#include \"data.h\"\n\n");
    grid(&mut c, "terrain", |hx| terrain_code(m.terrain(hx)));
    grid(&mut c, "roads", |hx| m.road_mask(hx));
    grid(&mut c, "small_rivers", |hx| m.river_masks(hx).0);
    grid(&mut c, "big_rivers", |hx| m.river_masks(hx).1);
    grid(&mut c, "crossings", |hx| m.crossing_mask(hx));
    c.push_str("const unit_info_t unit_info[NUNIT] = {\n");
    for (i, u) in m.units.iter().enumerate() {
        let _ = writeln!(
            c,
            "    {{{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}}}, /* {} */",
            (!u.serbian) as u8,
            kind_code(u.kind),
            u.hex.0,
            u.hex.1,
            u.when,
            u.strength,
            u.guns,
            u.morale,
            u.rest,
            u.ammunition,
            unit_text + i,
            u.id
        );
    }
    c.push_str("};\n\nconst place_t places[NPLACE] = {\n");
    for (i, p) in m.places.iter().enumerate() {
        let kind = (p.kind == map::PlaceKind::Height) as u8;
        let _ = writeln!(
            c,
            "    {{{kind}, {}, {}, {}, {}, {}}},",
            p.hex.0,
            p.hex.1,
            p.points,
            (!p.serbian) as u8,
            place_text + i
        );
    }
    c.push_str("};\n\n");
    for (i, t) in texts.iter().enumerate() {
        let _ = write!(c, "static const uint8_t text_{i}[] = {{");
        for b in t {
            let _ = write!(c, "{b}, ");
        }
        let _ = writeln!(c, "{END}}};");
    }
    c.push_str("\nconst uint8_t *const texts[NTEXT] = {\n");
    for i in 0..texts.len() {
        let _ = writeln!(c, "    text_{i},");
    }
    c.push_str("};\n\nconst uint8_t glyphs[NGLYPH][8] = {\n");
    for g in &font.glyphs {
        let _ = write!(c, "    {{");
        for r in g.rows {
            let _ = write!(c, "{r}, ");
        }
        let _ = writeln!(c, "}}, /* U+{:04X} */", g.ch as u32);
    }
    c.push_str("};\n\nconst uint8_t unit_pictures[6][UNIT_W / 4 * UNIT_H] = {\n");
    for serbian in [true, false] {
        for kind in [Kind::Infantry, Kind::Cavalry, Kind::Guns] {
            c.push_str("    {\n");
            bytes(
                &mut c,
                &art::picture_bytes(&art::unit_picture(serbian, kind), UNIT_W, UNIT_H),
            );
            c.push_str("\n    },\n");
        }
    }
    c.push_str("};\n\nconst uint8_t cursor_picture[CURSOR_W / 4 * CURSOR_H] = {\n");
    bytes(
        &mut c,
        &art::picture_bytes(&art::cursor_picture(), CURSOR_W, CURSOR_H),
    );
    c.push_str("\n};\n");
    Ok((c, h))
}

/// The first screen: the map, the units of the first turn and the cursor on
/// the first of them.
fn preview(m: &Map, font: &Font) -> Screen {
    let mut s = art::background(m, font);
    for u in m.units.iter().filter(|u| u.when == 0) {
        let (x, y) = center(u.hex);
        let pic = art::unit_picture(u.serbian, u.kind);
        art::stamp(
            &mut s,
            &pic,
            x - UNIT_W as i32 / 2,
            y - UNIT_H as i32 / 2,
            UNIT_W,
            UNIT_H,
            false,
        );
    }
    if let Some(u) = m.units.first() {
        let (x, y) = center(u.hex);
        let cur = art::cursor_picture();
        art::stamp(&mut s, &cur, x - 16, y - 10, CURSOR_W, CURSOR_H, true);
    }
    s
}

fn pgm(s: &Screen) -> Vec<u8> {
    let (w, h) = (art::WIDTH * 2, art::HEIGHT * 3);
    let mut out = format!("P5\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            out.push(s.px[(y / 3) * art::WIDTH + x / 2] * 85);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts() -> (Map, Font) {
        (
            Map::parse(include_str!("../data/map.txt")).unwrap(),
            Font::parse(include_str!("../data/font.txt")).unwrap(),
        )
    }

    #[test]
    fn every_text_has_its_letters_and_fits_the_panel() {
        let (m, f) = parts();
        let (c, _) = data(&m, &f, "").unwrap();
        assert!(c.contains("const unit_info_t unit_info"));
        for (name, t) in TEXTS {
            let most = if *name == "T_HELP" || name.starts_with("T_MSG_") {
                MESSAGE_CHARS
            } else {
                PANEL_CHARS
            };
            for line in t.split('\n') {
                assert!(line.chars().count() <= most, "{name}");
            }
        }
        for u in &m.units {
            let lines = wrap(&u.name, PANEL_CHARS);
            assert!(lines.len() <= 3, "{}", u.name);
            assert!(
                lines.iter().all(|l| l.chars().count() <= PANEL_CHARS),
                "{}",
                u.name
            );
        }
        for p in &m.places {
            assert!(p.name.chars().count() <= PANEL_CHARS, "{}", p.name);
        }
    }

    #[test]
    fn the_version_is_in_the_data() {
        let (m, f) = parts();
        assert_eq!(version_text("").unwrap(), "ПРОБНА ВЕРЗИЈА");
        assert_eq!(version_text("1.20.3").unwrap(), "ВЕРЗИЈА 1.20.3");
        assert!(version_text("10.20.30").is_err());
        let all = |v| data(&m, &f, v).unwrap().0;
        assert_ne!(all(""), all("1.20.3"));
    }

    #[test]
    fn the_image_has_every_byte_of_the_screen() {
        let (m, f) = parts();
        assert_eq!(art::background(&m, &f).video().len(), 128 * 256);
    }
}
