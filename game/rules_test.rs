// SPDX-License-Identifier: Apache-2.0

//! Runs the rules of the game alone, built for the host, with the data of
//! `data/map.txt`.

use std::ptr::addr_of;
use std::sync::Mutex;

const NONE: u8 = 0xff;
const D_E: u8 = 0;
const D_NE: u8 = 1;
const D_NW: u8 = 2;
const D_W: u8 = 3;
const D_SW: u8 = 4;
const D_SE: u8 = 5;
const D_N: u8 = 6;
const D_S: u8 = 7;

extern "C" {
    static mut cursor_col: u8;
    static mut cursor_row: u8;
    fn rules_init();
    fn hex_in_game(col: u8, row: u8) -> u8;
    fn hex_step(col: *mut u8, row: *mut u8, dir: u8) -> u8;
    fn unit_at(col: u8, row: u8) -> u8;
    fn place_at(col: u8, row: u8) -> u8;
    fn key_direction(key: u8) -> u8;
    fn key_is_help(key: u8) -> u8;
    fn cursor_move(dir: u8) -> u8;
}

/// The rules keep their state in globals, so the tests take turns.
static LOCK: Mutex<()> = Mutex::new(());

fn cursor() -> (u8, u8) {
    // SAFETY: the globals of the rules are read under LOCK.
    unsafe { (*addr_of!(cursor_col), *addr_of!(cursor_row)) }
}

fn step(col: u8, row: u8, dir: u8) -> Option<(u8, u8)> {
    let (mut c, mut r) = (col, row);
    // SAFETY: hex_step writes only the two bytes it is given.
    (unsafe { hex_step(&mut c, &mut r, dir) } != 0).then_some((c, r))
}

#[test]
fn the_cursor_starts_on_the_first_serbian_unit() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        assert_eq!(cursor(), (14, 9));
        assert_eq!(unit_at(14, 9), 0);
    }
}

#[test]
fn units_stand_where_the_map_puts_them() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        assert_eq!(unit_at(12, 4), 21, "the 44th regiment in Šabac");
        assert_eq!(unit_at(11, 3), NONE, "the divisions that come on day 3");
        assert_eq!(unit_at(0, 0), NONE);
        assert_eq!(place_at(12, 4), 0, "Šabac");
        assert_eq!(place_at(9, 9), 6, "Trojan");
        assert_eq!(place_at(1, 1), NONE);
    }
}

#[test]
fn a_step_and_the_step_back_meet() {
    let _l = LOCK.lock().unwrap();
    for row in 0..17 {
        for col in 0..16 {
            for dir in 0..6 {
                if let Some((c, r)) = step(col, row, dir) {
                    assert_eq!(
                        step(c, r, (dir + 3) % 6),
                        Some((col, row)),
                        "{col},{row} {dir}"
                    );
                }
            }
        }
    }
    assert_eq!(step(0, 0, D_W), None);
    assert_eq!(step(0, 0, D_NE), None);
    assert_eq!(step(15, 16, D_SE), None);
    assert_eq!(step(3, 4, D_N), Some((3, 2)));
    assert_eq!(step(3, 15, D_S), None);
    // In an even row the northwest neighbor is a column to the left; in an
    // odd row it is in the same column.
    assert_eq!(step(5, 4, D_NW), Some((4, 3)));
    assert_eq!(step(5, 3, D_NW), Some((5, 2)));
    assert_eq!(step(5, 3, D_SE), Some((6, 4)));
}

#[test]
fn hexes_outside_of_the_game() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules.
    unsafe {
        assert_eq!(hex_in_game(15, 9), 0, "the last hex of an odd row");
        assert_eq!(hex_in_game(0, 0), 0, "north of the Sava");
        assert_eq!(hex_in_game(14, 9), 1);
        assert_eq!(hex_in_game(16, 0), 0);
        assert_eq!(hex_in_game(0, 17), 0);
    }
}

#[test]
fn keys_move_the_cursor() {
    let _l = LOCK.lock().unwrap();
    let keys = [
        (0xf6, D_E),
        (0xf9, D_NE),
        (0xf7, D_NW),
        (0xf4, D_W),
        (0xf1, D_SW),
        (0xf3, D_SE),
        (0xf8, D_N),
        (0xf2, D_S),
        (b'6', D_E),
        (b'd', D_E),
        (b'D', D_E),
        (b'q', D_NW),
        (b'w', D_N),
        (b'x', D_S),
        (0xc3, D_E),
        (0xc4, D_W),
        (b'5', NONE),
        (b'm', NONE),
    ];
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        for (k, d) in keys {
            assert_eq!(key_direction(k), d, "key {k:02x}");
            assert_eq!(key_is_help(k), 0, "key {k:02x}");
        }
        // Up and down keep the column, in even and in odd rows.
        for (row, up, down) in [(8, D_NE, D_SE), (9, D_NW, D_SW)] {
            cursor_row = row;
            assert_eq!(key_direction(0xc1), up, "up from row {row}");
            assert_eq!(key_direction(0xc2), down, "down from row {row}");
        }
        rules_init();
        for k in [b'?', b'/', b'h', b'H'] {
            assert_eq!(key_is_help(k), 1, "key {k:02x}");
            assert_eq!(key_direction(k), NONE, "key {k:02x}");
        }
        rules_init();
        assert_eq!(cursor_move(D_E), 0, "15,9 is not in the game");
        assert_eq!(cursor(), (14, 9));
        assert_eq!(cursor_move(D_W), 1);
        assert_eq!(cursor(), (13, 9));
        assert_eq!(cursor_move(D_NW), 1);
        assert_eq!(cursor(), (13, 8));
        for _ in 0..4 {
            cursor_move(D_N);
        }
        assert_eq!(cursor(), (13, 0));
        assert_eq!(cursor_move(D_N), 0);
    }
}

#[test]
fn the_arrows_alone_reach_every_hex() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        let start = (cursor_col, cursor_row);
        let mut seen = std::collections::HashSet::from([start]);
        let mut todo = vec![start];
        while let Some((col, row)) = todo.pop() {
            for key in 0xc1..=0xc4 {
                cursor_col = col;
                cursor_row = row;
                cursor_move(key_direction(key));
                let to = (cursor_col, cursor_row);
                if seen.insert(to) {
                    todo.push(to);
                }
            }
        }
        rules_init();
        for row in 0..18 {
            for col in 0..16 {
                let inside = hex_in_game(col, row) != 0;
                assert_eq!(seen.contains(&(col, row)), inside, "{col},{row}");
            }
        }
    }
}
