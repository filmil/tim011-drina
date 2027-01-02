// SPDX-License-Identifier: Apache-2.0

//! Switches the simulated TIM-011 on, with the new boot and keyboard ROMs
//! and the game's diskette, and plays: the game must start by itself and
//! soon, show the map and the units, and move the cursor with the keys.

use std::collections::HashMap;
use std::env;
use std::fs;
use tim011::disk::Disk;
use tim011::machine::{Machine, FRAME_CYCLES};
use tim011::CLOCK_HZ;

/// The boot sector maps logical address L to physical 40000h + L.
const RAM: u32 = 0x40000;
/// The map is left of this byte column and above this row.
const MAP_COLS: usize = 96;
const MAP_ROWS: usize = 246;
/// The size of a unit_t in rules.h, and where its fields are.
const UNIT: u32 = 13;
const U_SIDE: u32 = 0;
const U_KIND: u32 = 1;
const U_COL: u32 = 2;
const U_ROW: u32 = 3;
const U_REST: u32 = 7;
const U_ON_MAP: u32 = 9;
const U_DUG: u32 = 10;
const U_ORDERED: u32 = 11;
/// A unit's picture: 4 byte columns of 12 rows.
const UNIT_COLS: usize = 4;
const UNIT_ROWS: usize = 12;
/// A number that data.h defines.
fn defined(name: &str) -> u32 {
    let text = String::from_utf8(read("DATA_H")).unwrap();
    text.lines()
        .find_map(|l| l.strip_prefix(&format!("#define {name} ")))
        .unwrap_or_else(|| panic!("data.h defines no {name}"))
        .trim()
        .parse()
        .unwrap()
}

/// The cursor picture: 8 byte columns of 21 rows, the center of its hex at
/// pixel 16 and row 10.
const CURSOR_COLS: usize = 8;
const CURSOR_ROWS: usize = 21;

/// The first byte column and row of the cursor around a hex.
fn cursor_block(col: u8, row: u8) -> (usize, usize) {
    let x = 24 * col as usize + 12 + if row % 2 == 1 { 12 } else { 0 };
    (
        x / 4 - CURSOR_COLS / 2,
        14 * row as usize + 9 - CURSOR_ROWS / 2,
    )
}

/// Keys of the keypad: row and bit of the keyboard matrix.
const KEYPAD_4: (usize, u8) = (7, 2);
const KEYPAD_8: (usize, u8) = (8, 1);
const KEYPAD_2: (usize, u8) = (10, 2);

fn read(var: &str) -> Vec<u8> {
    let path = env::var(var).unwrap_or_else(|_| panic!("{var} is not set"));
    fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The symbols of the linker's map file.
fn symbols() -> HashMap<String, u32> {
    let text = String::from_utf8(read("MAP")).unwrap();
    text.lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let addr = u32::from_str_radix(w.next()?, 16).ok()?;
            let name = w.next()?;
            let symbol = name.starts_with('_') || name.starts_with("s__");
            symbol.then(|| (name.to_string(), addr))
        })
        .collect()
}

struct Game {
    m: Machine,
    syms: HashMap<String, u32>,
    program: Vec<u8>,
    /// The picture of the map that the boot sector puts on the screen.
    image: Vec<u8>,
    /// Seconds since power on.
    time: f64,
}

impl Game {
    fn new() -> Game {
        let mut m = Machine::new(&read("BOOT_ROM"), &read("KEYBOARD_ROM"), 48_000).unwrap();
        m.insert(0, Some(Disk::from_image(read("DISK"), true).unwrap()));
        Game {
            m,
            syms: symbols(),
            program: read("GAME"),
            image: read("IMAGE"),
            time: 0.0,
        }
    }

    fn run(&mut self, seconds: f64) {
        let mut left = (seconds * f64::from(CLOCK_HZ)) as u64;
        while left > 0 {
            let n = left.min(u64::from(FRAME_CYCLES)) as u32;
            self.m.run(n);
            self.m.take_samples();
            left -= u64::from(n);
        }
        self.time += seconds;
    }

    fn peek(&mut self, name: &str, offset: u32) -> u8 {
        self.m.peek(RAM + self.syms[name] + offset)
    }

    fn cursor(&mut self) -> (u8, u8) {
        (self.peek("_cursor_col", 0), self.peek("_cursor_row", 0))
    }

    /// A byte of the game as it was loaded.
    fn rom(&self, name: &str, offset: usize) -> u8 {
        self.program[self.syms[name] as usize - 0x100 + offset]
    }

    fn vram(&self, col: usize, row: usize) -> u8 {
        self.m.video_memory().0[col << 8 | row]
    }

    fn press(&mut self, (row, bit): (usize, u8)) {
        self.m.keyboard().set_key(row, bit, true);
        self.run(0.1);
        self.m.keyboard().set_key(row, bit, false);
        self.run(0.3);
    }

    /// Waits until the game has drawn its first screen.
    fn start(&mut self) {
        while self.time < 20.0 {
            self.run(0.25);
            if self.peek("_started", 0) == 1 {
                return;
            }
        }
        panic!("the game did not start in 20 s");
    }

    /// What a byte of the map should hold without the cursor: a unit's
    /// picture where a unit stands, else the map.
    fn expected(&mut self, col: usize, row: usize) -> u8 {
        for (ux, uy, pic) in self.unit_boxes() {
            if (ux..ux + UNIT_COLS).contains(&col) && (uy..uy + UNIT_ROWS).contains(&row) {
                return self.rom(
                    "_unit_pictures",
                    pic * UNIT_COLS * UNIT_ROWS + (col - ux) * UNIT_ROWS + row - uy,
                );
            }
        }
        self.image[col * 256 + row]
    }

    /// Keeps the screen as a grey picture among the outputs of the test, in
    /// which a pixel is two wide and three high, as on the monitor.
    fn keep_picture(&self, name: &str) {
        let Ok(dir) = env::var("TEST_UNDECLARED_OUTPUTS_DIR") else {
            return;
        };
        let (vram, _) = self.m.video_memory();
        let mut out = b"P5\n1024 768\n255\n".to_vec();
        for y in 0..768 {
            for x in 0..1024 {
                let (px, row) = (x / 2, y / 3);
                let byte = vram[(px / 4) << 8 | row];
                out.push(((byte >> (2 * (px % 4))) & 3) * 85);
            }
        }
        fs::write(format!("{dir}/{name}.pgm"), out).unwrap();
    }

    fn panel_lit(&self) -> usize {
        (97..128)
            .flat_map(|c| (0..MAP_ROWS).map(move |r| (c, r)))
            .filter(|&(c, r)| self.vram(c, r) != 0)
            .count()
    }

    /// The byte columns and rows of each unit on the map.
    fn unit_boxes(&mut self) -> Vec<(usize, usize, usize)> {
        let n = defined("NUNIT");
        let mut out = Vec::new();
        for i in 0..n {
            let b = i * UNIT;
            if self.peek("_units", b + U_ON_MAP) == 0 {
                continue;
            }
            let (c, r) = (
                self.peek("_units", b + U_COL) as usize,
                self.peek("_units", b + U_ROW) as usize,
            );
            let x = 24 * c + 12 + if r % 2 == 1 { 12 } else { 0 };
            let pic = self.peek("_units", b + U_SIDE) as usize * 3
                + self.peek("_units", b + U_KIND) as usize;
            out.push(((x - 8) / 4, 14 * r + 9 - 6, pic));
        }
        out
    }
}

#[test]
fn the_variables_leave_room_for_the_stack() {
    let syms = symbols();
    // The stack grows down from the top of memory; 1 KB is plenty.
    assert!(
        syms["s__END"] <= 0xfc00,
        "the variables end at {:x}",
        syms["s__END"]
    );
    // The picture of the map is not part of the program.
    assert!(read("GAME").len() < 16 * 1024);
}

#[test]
fn the_game_starts_by_itself_within_seven_seconds() {
    let mut g = Game::new();
    g.start();
    g.keep_picture("first");
    println!("the game runs {} s after power on", g.time);
    assert!(g.time <= 7.0, "the game took {} s", g.time);
    assert!(!g.m.motor(), "the motor stops after loading");
    assert_eq!(g.cursor(), (14, 9), "on the first Serbian unit");
}

#[test]
fn the_screen_shows_the_map_and_the_units() {
    let mut g = Game::new();
    g.start();
    let units = g.unit_boxes();
    assert_eq!(units.len(), 18, "the units of the first morning");
    let (cx, cy) = cursor_block(14, 9);
    let mut differ = 0;
    for col in 0..MAP_COLS {
        for row in 0..MAP_ROWS {
            let want = g.expected(col, row);
            let got = g.vram(col, row);
            if (cx..cx + CURSOR_COLS).contains(&col) && (cy..cy + CURSOR_ROWS).contains(&row) {
                // The game ORs the cursor onto what is there.
                let pic = g.rom("_cursor_picture", (col - cx) * CURSOR_ROWS + row - cy);
                assert_eq!(got, want | pic, "the cursor at {col},{row}");
            } else if got != want {
                differ += 1;
            }
        }
    }
    assert_eq!(differ, 0, "bytes that differ from the map and the units");
    let lit = (0..CURSOR_COLS * CURSOR_ROWS)
        .filter(|&i| g.rom("_cursor_picture", i) != 0)
        .count();
    assert!(lit > 30, "the cursor has {lit} lit bytes");
}

/// The bytes of the side panel below the date.
fn panel(g: &Game) -> Vec<u8> {
    (97..128)
        .flat_map(|c| (27..MAP_ROWS).map(move |r| (c, r)))
        .map(|(c, r)| g.vram(c, r))
        .collect()
}

#[test]
fn the_arrow_keys_move_the_cursor() {
    let mut g = Game::new();
    g.start();
    assert_eq!(g.cursor(), (14, 9));
    for (name, key, to) in [
        ("up", (0, 0), (14, 8)),
        ("up", (0, 0), (14, 7)),
        ("left", (4, 0), (13, 7)),
        ("down", (1, 0), (13, 8)),
        ("down", (1, 0), (13, 9)),
        ("right", (5, 0), (14, 9)),
    ] {
        g.press(key);
        assert_eq!(g.cursor(), to, "{name}");
    }
}

#[test]
fn the_cursor_cut_by_the_edge_of_the_map_leaves_it_whole() {
    let mut g = Game::new();
    g.start();
    // From 14,9 up to the top row, where the cursor sticks out of the map.
    for _ in 0..5 {
        g.press(KEYPAD_8);
    }
    assert_eq!(g.cursor(), (14, 1));
    g.m.type_text("q");
    g.run(0.5);
    assert_eq!(g.cursor(), (14, 0));
    g.press(KEYPAD_2);
    assert_eq!(g.cursor(), (14, 2));
    // The cursor around 14,0 covers byte columns 86 to 93, from row 0.
    let cx = (24 * 14 + 12) / 4 - CURSOR_COLS / 2;
    for col in cx..cx + CURSOR_COLS {
        for row in 0..12 {
            assert_eq!(g.vram(col, row), g.expected(col, row), "{col},{row}");
        }
    }
}

#[test]
fn the_help_comes_first_and_the_question_mark_brings_it_back() {
    let mut g = Game::new();
    g.start();
    assert_eq!(g.peek("_help", 0), 1, "the help is shown at the start");
    let help = panel(&g);
    // The E, the D and the C at the right edge are whole: each has pixels
    // in both of its columns.
    for row in [60, 69, 78] {
        for col in [126, 127] {
            assert!((row..row + 8).any(|r| g.vram(col, r) != 0), "{col},{row}");
        }
    }
    // The version is between the orders and the side that gives them.
    let rows = |r: std::ops::Range<usize>| {
        r.flat_map(|r| (97..128).map(move |c| (c, r)))
            .filter(|&(c, r)| g.vram(c, r) != 0)
            .count()
    };
    assert!(rows(203..211) > 30, "the version");
    assert_eq!((rows(200..203), rows(211..215)), (0, 0), "around it");
    g.m.type_text("?");
    g.run(0.5);
    assert_eq!(g.peek("_help", 0), 0);
    let unit = panel(&g);
    assert_ne!(unit, help, "the panel shows the unit");
    g.m.type_text("H");
    g.run(0.5);
    assert_eq!(panel(&g), help, "H brings the help back");
    g.press(KEYPAD_4);
    assert_eq!(g.peek("_help", 0), 0, "moving the cursor ends the help");
    // The line of messages names the keys, and the help key.
    let lit = (0..128)
        .filter(|&c| (248..256).any(|r| g.vram(c, r) != 0))
        .count();
    assert!(lit > 50, "the line of messages has {lit} lit columns");
}

#[test]
fn the_keypad_and_letters_move_the_cursor_and_the_panel_follows() {
    let mut g = Game::new();
    g.start();
    let panel = g.panel_lit();
    g.press(KEYPAD_4);
    assert_eq!(g.cursor(), (13, 9));
    assert_ne!(g.panel_lit(), panel, "no unit on 13,9: the panel changed");
    g.press(KEYPAD_8);
    assert_eq!(g.cursor(), (13, 7));
    g.m.type_text("q");
    g.run(0.5);
    assert_eq!(g.cursor(), (13, 6), "q goes northwest");
    g.keep_picture("moved");
    // Where the cursor was at the start, the map and the unit are whole
    // again.
    let (cx, cy) = cursor_block(14, 9);
    for col in cx..cx + CURSOR_COLS {
        for row in cy..cy + CURSOR_ROWS {
            assert_eq!(g.vram(col, row), g.expected(col, row), "{col},{row}");
        }
    }
}

/// Types a text, and lets the game take it.
fn type_keys(g: &mut Game, text: &str) {
    for c in text.chars() {
        g.m.type_text(&c.to_string());
        g.run(0.6);
    }
}

/// The bytes of the map that differ from the map with its units, outside of
/// the cursor and of the units that had their order, which are shaded.
fn map_faults(g: &mut Game) -> usize {
    let (c, r) = g.cursor();
    let (cx, cy) = cursor_block(c, r);
    let mut shaded = Vec::new();
    for b in (0..defined("NUNIT")).map(|i| i * UNIT) {
        if g.peek("_units", b + U_ORDERED) != 0 {
            let (c, r) = (g.peek("_units", b + U_COL), g.peek("_units", b + U_ROW));
            let x = 24 * usize::from(c) + 12 + if r % 2 == 1 { 12 } else { 0 };
            shaded.push(((x - 8) / 4, 14 * usize::from(r) + 9 - 6));
        }
    }
    let mut n = 0;
    for col in 0..MAP_COLS {
        for row in 0..MAP_ROWS {
            let inside = |x: usize, y: usize, w: usize, h: usize| {
                (x..x + w).contains(&col) && (y..y + h).contains(&row)
            };
            if inside(cx, cy, CURSOR_COLS, CURSOR_ROWS) {
                continue;
            }
            let mut want = g.expected(col, row);
            if shaded
                .iter()
                .any(|&(x, y)| inside(x, y, UNIT_COLS, UNIT_ROWS))
            {
                want &= 0xaa;
            }
            n += usize::from(g.vram(col, row) != want);
        }
    }
    n
}

#[test]
fn a_march_from_the_keyboard() {
    let mut g = Game::new();
    g.start();
    assert_eq!(map_faults(&mut g), 0);
    type_keys(&mut g, "m");
    g.run(1.0);
    assert_eq!(g.peek("_marching", 0), 0);
    assert!(map_faults(&mut g) > 20, "the marks are on the map");
    g.keep_picture("march");
    // Escape takes the marks away, and nothing has moved.
    type_keys(&mut g, "\x1b");
    g.run(1.0);
    assert_eq!(g.peek("_marching", 0), 255);
    assert_eq!(map_faults(&mut g), 0);
    // One hex to the west and then up, with Enter to go.
    type_keys(&mut g, "maq\r");
    g.run(2.0);
    assert_eq!(g.cursor(), (13, 8));
    assert_eq!(
        (g.peek("_units", U_COL), g.peek("_units", U_ROW)),
        (13, 8),
        "the first brigade marched"
    );
    assert_eq!(g.peek("_units", U_ORDERED), 1);
    assert_eq!(map_faults(&mut g), 0, "the map is whole after the march");
    g.keep_picture("marched");
    // A second march in the same turn is refused.
    type_keys(&mut g, "m");
    assert_eq!(g.peek("_marching", 0), 255);
}

#[test]
fn orders_and_the_turns_of_two_players() {
    let mut g = Game::new();
    g.start();
    let rest = g.peek("_units", U_REST);
    type_keys(&mut g, "o");
    assert_eq!(g.peek("_units", U_REST), rest + 3);
    // Space goes to the next unit, which digs in.
    type_keys(&mut g, " u");
    assert_eq!(g.peek("_units", UNIT + U_DUG), 1);
    assert_eq!(g.cursor(), (14, 11));
    assert_eq!(map_faults(&mut g), 0);
    g.keep_picture("orders");
    // The end of the turn asks first, and any other key goes back.
    type_keys(&mut g, "ko");
    assert_eq!(g.peek("_side", 0), 0);
    type_keys(&mut g, "kk");
    g.run(1.0);
    assert_eq!((g.peek("_side", 0), g.peek("_turn", 0)), (1, 0));
    assert_eq!(map_faults(&mut g), 0, "every unit is bright again");
    g.keep_picture("austria");
    type_keys(&mut g, "kk");
    g.run(1.0);
    assert_eq!((g.peek("_side", 0), g.peek("_turn", 0)), (0, 1));
    assert!(g.unit_boxes().len() > 18, "more units in the afternoon");
    assert_eq!(map_faults(&mut g), 0);
}

#[test]
fn a_march_through_a_unit_of_the_same_side() {
    let mut g = Game::new();
    g.start();
    // The brigade on 14,7 rests, which makes it darker. Then the one on
    // 14,9 marches north through it.
    g.press(KEYPAD_8);
    type_keys(&mut g, "o");
    g.press(KEYPAD_2);
    type_keys(&mut g, "m?");
    assert_eq!(g.peek("_help", 0), 1, "the help during a march");
    for _ in 0..3 {
        g.press((0, 0));
    }
    assert_eq!(g.cursor(), (14, 6));
    type_keys(&mut g, "\r");
    g.run(2.0);
    assert_eq!(g.peek("_help", 0), 0);
    assert_eq!((g.peek("_units", U_COL), g.peek("_units", U_ROW)), (14, 6));
    let way: Vec<(u8, u8)> = (0..3)
        .map(|k| (g.peek("_path_col", k), g.peek("_path_row", k)))
        .collect();
    assert!(way.contains(&(14, 7)), "the way was {way:?}");
    assert_eq!(map_faults(&mut g), 0);
}

#[test]
fn the_end_of_the_battle() {
    let mut g = Game::new();
    g.start();
    for _ in 0..30 {
        type_keys(&mut g, "kkkk");
    }
    g.run(1.0);
    assert_eq!((g.peek("_turn", 0), g.peek("_over", 0)), (29, 1));
    g.keep_picture("over");
    assert_eq!(map_faults(&mut g), 0);
    type_keys(&mut g, "mk ");
    assert_eq!(g.peek("_marching", 0), 255, "no orders after the end");
}
