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
const UNIT: u32 = 10;
const U_SIDE: u32 = 0;
const U_KIND: u32 = 1;
const U_COL: u32 = 2;
const U_ROW: u32 = 3;
const U_ON_MAP: u32 = 9;
/// A unit's picture: 4 byte columns of 12 rows.
const UNIT_COLS: usize = 4;
const UNIT_ROWS: usize = 12;
/// Keys of the keypad: row and bit of the keyboard matrix.
const KEYPAD_4: (usize, u8) = (7, 2);
const KEYPAD_8: (usize, u8) = (8, 1);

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
            name.starts_with('_').then(|| (name.to_string(), addr))
        })
        .collect()
}

struct Game {
    m: Machine,
    syms: HashMap<String, u32>,
    program: Vec<u8>,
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

    /// Waits until the game has drawn its first screen: until the cursor
    /// picture is on it.
    fn start(&mut self) {
        while self.time < 20.0 {
            self.run(0.25);
            if self.m.cpu_state().0 >= 0x100
                && self.m.cpu_state().0 < 0xfc00
                && self.m.peek(RAM + self.syms["_main"]) != 0
            {
                let (c, r) = self.cursor();
                if (c, r) != (0, 0) && self.panel_lit() > 100 {
                    return;
                }
            }
        }
        panic!("the game did not start in 20 s");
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
        let n = (self.syms["_cursor_col"] - self.syms["_units"]) / UNIT;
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
    let (cc, cr) = g.cursor();
    let cx = (24 * cc as usize + 12 + if cr % 2 == 1 { 12 } else { 0 }) / 4 - 4;
    let cy = 14 * cr as usize + 9 - 10;
    let mut units_seen = 0;
    for &(ux, uy, pic) in &units {
        for i in 0..UNIT_COLS {
            for j in 0..UNIT_ROWS {
                if (cx..cx + 8).contains(&(ux + i)) && (cy..cy + 21).contains(&(uy + j)) {
                    continue;
                }
                let want = g.rom(
                    "_unit_pictures",
                    pic * UNIT_COLS * UNIT_ROWS + i * UNIT_ROWS + j,
                );
                assert_eq!(g.vram(ux + i, uy + j), want, "unit at {ux},{uy}");
            }
        }
        units_seen += 1;
    }
    assert_eq!(units_seen, units.len());
    let mut differ = 0;
    for col in 0..MAP_COLS {
        for row in 0..MAP_ROWS {
            let in_unit = units.iter().any(|&(ux, uy, _)| {
                (ux..ux + UNIT_COLS).contains(&col) && (uy..uy + UNIT_ROWS).contains(&row)
            });
            let in_cursor = (cx..cx + 8).contains(&col) && (cy..cy + 21).contains(&row);
            if !in_unit && !in_cursor && g.vram(col, row) != g.rom("_screen_image", col * 256 + row)
            {
                differ += 1;
            }
        }
    }
    assert_eq!(differ, 0, "bytes of the map that differ from its picture");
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
    // The map under the old places of the cursor is whole again.
    for row in 14 * 9 + 9 - 10..14 * 9 + 9 + 11 {
        for col in 80..88 {
            let under_unit = g.unit_boxes().iter().any(|&(ux, uy, _)| {
                (ux..ux + UNIT_COLS).contains(&col) && (uy..uy + UNIT_ROWS).contains(&row)
            });
            if !under_unit {
                assert_eq!(
                    g.vram(col, row),
                    g.rom("_screen_image", col * 256 + row),
                    "{col},{row}"
                );
            }
        }
    }
}
