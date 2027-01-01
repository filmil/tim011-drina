// SPDX-License-Identifier: Apache-2.0

//! Runs the rules of the game alone, built for the host, with the data of
//! `data/map.txt`.

use std::collections::{HashMap, HashSet};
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

const NUNIT: usize = 26;
const NCOL: usize = 16;
const NROW: usize = 17;
const SERBIA: u8 = 0;
const AUSTRIA: u8 = 1;
const CAVALRY: u8 = 1;
/// The cavalry division, and the 44th regiment, which stands in Šabac.
const KONJ: usize = 6;
const INF44: usize = 21;

/// A unit, as game/rules.h has it.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Unit {
    side: u8,
    kind: u8,
    col: u8,
    row: u8,
    strength: u8,
    guns: u8,
    morale: u8,
    rest: u8,
    ammunition: u8,
    on_map: u8,
    dug: u8,
    ordered: u8,
    arrived: u8,
}

type Grid = [[u8; NCOL]; NROW];

extern "C" {
    static mut units: [Unit; NUNIT];
    static mut turn: u8;
    static mut side: u8;
    static mut over: u8;
    static march_cost: Grid;
    static path_col: [u8; 12];
    static path_row: [u8; 12];
    static terrain: Grid;
    static roads: Grid;
    static small_rivers: Grid;
    static big_rivers: Grid;
    static crossings: Grid;
    fn key_order(key: u8) -> u8;
    fn unit_ready(i: u8) -> u8;
    fn unit_points(i: u8) -> u8;
    fn unit_next(i: u8) -> u8;
    fn side_points(s: u8) -> u8;
    fn march_find(i: u8);
    fn march_can(col: u8, row: u8) -> u8;
    fn march_go(i: u8, col: u8, row: u8) -> u8;
    fn order_dig(i: u8);
    fn order_rest(i: u8);
    fn turn_end();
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
        let mut seen = HashSet::from([start]);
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

/// Every unit on the map, as a list.
fn all_units() -> Vec<Unit> {
    // SAFETY: read under LOCK.
    unsafe { *addr_of!(units) }.to_vec()
}

fn set_unit(i: usize, f: impl Fn(&mut Unit)) {
    // SAFETY: written under LOCK.
    unsafe { f(&mut (*std::ptr::addr_of_mut!(units))[i]) }
}

/// The cost of each march of a unit, worked out again in a plain way: every
/// step is tried until nothing gets cheaper.
fn plain_costs(i: usize) -> HashMap<(u8, u8), u8> {
    let list = all_units();
    let me = list[i];
    // SAFETY: reads tables that do not change, and a function without state.
    let (points, tr, ro, sm, bi, cr) = unsafe {
        (
            unit_points(i as u8),
            terrain,
            roads,
            small_rivers,
            big_rivers,
            crossings,
        )
    };
    let at = |g: &Grid, h: (u8, u8)| g[h.1 as usize][h.0 as usize];
    let has = |g: &Grid, h: (u8, u8), d: u8| at(g, h) >> d & 1 == 1;
    let enemies: Vec<(u8, u8)> = list
        .iter()
        .filter(|u| u.on_map != 0 && u.side != me.side)
        .map(|u| (u.col, u.row))
        .collect();
    let near = |h: (u8, u8)| {
        (0..6).any(|d| {
            (!has(&bi, h, d) || has(&cr, h, d))
                && step(h.0, h.1, d).is_some_and(|n| enemies.contains(&n))
        })
    };
    let start = (me.col, me.row);
    let mut cost = HashMap::from([(start, 0u8)]);
    loop {
        let mut better = false;
        for (h, c) in cost.clone() {
            if h != start && near(h) {
                continue;
            }
            for d in 0..6 {
                let Some(n) = step(h.0, h.1, d) else { continue };
                if at(&tr, n) == 5 || enemies.contains(&n) {
                    continue;
                }
                let t = if has(&bi, h, d) {
                    if h != start || !has(&cr, h, d) {
                        continue;
                    }
                    points
                } else if has(&ro, h, d) {
                    c + 1
                } else {
                    c + [2, 3, 3, 4, 2][at(&tr, n) as usize] + 2 * has(&sm, h, d) as u8
                };
                if t <= points && cost.get(&n).is_none_or(|&old| t < old) {
                    cost.insert(n, t);
                    better = true;
                }
            }
        }
        if !better {
            return cost;
        }
    }
}

#[test]
fn a_march_costs_what_the_design_says() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        let mut hexes = 0;
        for (i, u) in all_units().iter().enumerate() {
            if u.on_map == 0 {
                continue;
            }
            march_find(i as u8);
            let want = plain_costs(i);
            for row in 0..NROW as u8 {
                for col in 0..NCOL as u8 {
                    let got = (*addr_of!(march_cost))[row as usize][col as usize];
                    let w = want.get(&(col, row)).copied().unwrap_or(NONE);
                    assert_eq!(got, w, "unit {i} to {col},{row}");
                    let stop = got != NONE && unit_at(col, row) == NONE;
                    assert_eq!(march_can(col, row) != 0, stop, "unit {i} on {col},{row}");
                    hexes += stop as usize;
                }
            }
        }
        assert!(hexes > 200, "only {hexes} marches in all");
    }
}

#[test]
fn a_march_moves_the_unit_along_a_way_and_is_its_order() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        order_dig(0);
        assert_eq!(all_units()[0].dug, 1);
        set_unit(0, |u| u.ordered = 0);
        march_find(0);
        // The farthest hex that it can stop on.
        let (to, _) = plain_costs(0)
            .into_iter()
            .filter(|&((c, r), _)| march_can(c, r) != 0)
            .max_by_key(|&(h, c)| (c, h))
            .unwrap();
        let n = march_go(0, to.0, to.1) as usize;
        assert!(n >= 2, "a march of {n} hexes");
        let mut at = (14, 9);
        for k in 0..n {
            let next = ((*addr_of!(path_col))[k], (*addr_of!(path_row))[k]);
            assert!((0..6).any(|d| step(at.0, at.1, d) == Some(next)));
            at = next;
        }
        assert_eq!(at, to);
        let u = all_units()[0];
        assert_eq!((u.col, u.row), to);
        assert_eq!((u.ordered, u.dug), (1, 0), "a march leaves the trenches");
        assert_eq!(u.rest, 5 - 2, "a long march tires by 2");
        assert_eq!(unit_points(0), 4, "a tired unit has half of its points");
        assert_eq!(unit_ready(0), 0);
        march_find(0);
        assert_eq!(march_go(0, 14, 9), 0, "only one order in a turn");
        assert_eq!(march_go(1, 14, 10), 0, "the search was for another unit");
    }
}

#[test]
fn a_big_river_takes_all_the_points_and_a_crossing() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        let edge = (0..6).find(|&d| step(12, 4, d) == Some((11, 3))).unwrap();
        let cost = |c: usize, r: usize| (*addr_of!(march_cost))[r][c];
        march_find(INF44 as u8);
        assert_eq!(cost(11, 3), 8, "over the Sava at Šabac");
        // From a hex next to Šabac there is no way over in the same turn.
        let back = step(12, 4, (edge + 3) % 6).unwrap();
        set_unit(INF44, |u| (u.col, u.row) = back);
        march_find(INF44 as u8);
        assert_eq!(cost(11, 3), NONE);
        assert_ne!(cost(12, 4), NONE, "but Šabac is near");
    }
}

#[test]
fn a_march_ends_next_to_an_enemy_and_takes_places() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        // Alone on the map but for an enemy: only hexes next to it stop a
        // march, and the enemy's own hex cannot be entered.
        for i in 0..NUNIT {
            set_unit(i, |u| u.on_map = 0);
        }
        set_unit(KONJ, |u| (u.on_map, u.col, u.row) = (1, 10, 10));
        set_unit(INF44, |u| (u.on_map, u.col, u.row) = (1, 8, 10));
        assert_eq!(all_units()[KONJ].kind, CAVALRY);
        march_find(KONJ as u8);
        assert_eq!(march_can(8, 10), 0, "the enemy is there");
        assert_eq!(march_can(9, 10), 1, "next to the enemy");
        assert_eq!(march_can(9, 9), 1, "Trojan");
        let before = (side_points(SERBIA), side_points(AUSTRIA));
        // Rašuljača, at 5,9, is Austrian, worth 10 points, until somebody
        // else comes.
        set_unit(KONJ, |u| (u.col, u.row) = (6, 9));
        set_unit(INF44, |u| (u.col, u.row) = (12, 4));
        march_find(KONJ as u8);
        assert!(march_go(KONJ as u8, 5, 9) > 0);
        assert_eq!(side_points(SERBIA), before.0 + 10);
        assert_eq!(side_points(AUSTRIA), before.1 - 10);
    }
}

#[test]
fn digging_in_and_rest_have_their_limits() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        for want in [1, 2, 3, 3] {
            set_unit(0, |u| u.ordered = 0);
            order_dig(0);
            assert_eq!(all_units()[0].dug, want);
        }
        // Rest and morale grow by 3 and 1, up to 10.
        for (rest, morale) in [(8, 10), (10, 10), (10, 10)] {
            set_unit(0, |u| u.ordered = 0);
            order_rest(0);
            let u = all_units()[0];
            assert_eq!((u.rest, u.morale), (rest, morale));
        }
        order_rest(INF44 as u8);
        assert_eq!(all_units()[INF44].ordered, 0, "it is not their turn");
    }
}

#[test]
fn the_sides_take_turns_for_ten_days() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        assert_eq!(march_can(13, 9), 0, "no march was looked for yet");
        let on_map = || all_units().iter().filter(|u| u.on_map != 0).count();
        assert_eq!(on_map(), 18);
        for t in 0..30 {
            assert_eq!((turn, side, over), (t, SERBIA, 0));
            let first = unit_next(NUNIT as u8 - 1);
            assert_eq!(cursor(), {
                let u = all_units()[first as usize];
                (u.col, u.row)
            });
            order_rest(first);
            assert_ne!(unit_next(first), first, "it has its order");
            turn_end();
            assert_eq!((turn, side, over), (t, AUSTRIA, 0));
            assert!(all_units().iter().all(|u| u.ordered == 0));
            turn_end();
            // Three divisions and the howitzers come to one hex; each finds
            // its own room near it.
            let mut seen = HashSet::new();
            for u in all_units().iter().filter(|u| u.on_map != 0) {
                assert!(seen.insert((u.col, u.row)), "two units on one hex");
            }
        }
        assert_eq!(on_map(), NUNIT, "every unit came");
        assert_eq!((turn, over), (29, 1));
        assert_eq!(unit_next(0), NONE, "no orders after the end");
        turn_end();
        assert_eq!((turn, over), (29, 1));
    }
}

#[test]
fn keys_give_orders_and_do_not_move_the_cursor() {
    // SAFETY: functions without state, but for the row of the cursor.
    let _l = LOCK.lock().unwrap();
    unsafe {
        for (k, o) in [
            (b'm', 1),
            (b'M', 1),
            (b'U', 2),
            (b'y', 2),
            (b'o', 3),
            (b'K', 4),
            (b' ', 5),
            (b'q', 0),
            (b'?', 0),
        ] {
            assert_eq!(key_order(k), o, "key {k:02x}");
            assert!(o == 0 || key_direction(k) == NONE && key_is_help(k) == 0);
        }
    }
}

/// Leaves only the cavalry division and one enemy on the map.
fn two_units(cavalry: (u8, u8), enemy: Option<(u8, u8)>) {
    for i in 0..NUNIT {
        set_unit(i, |u| u.on_map = 0);
    }
    set_unit(KONJ, |u| {
        (u.on_map, u.col, u.row, u.rest) = (1, cavalry.0, cavalry.1, 9)
    });
    if let Some(e) = enemy {
        set_unit(INF44, |u| (u.on_map, u.col, u.row) = (1, e.0, e.1));
    }
}

/// The costs of the marches of the cavalry division.
fn cavalry_costs() -> Grid {
    // SAFETY: called under LOCK.
    unsafe {
        march_find(KONJ as u8);
        *addr_of!(march_cost)
    }
}

fn hexes() -> Vec<(u8, u8)> {
    (0..NROW as u8)
        .flat_map(|r| (0..NCOL as u8).map(move |c| (c, r)))
        // SAFETY: reads a table that does not change.
        .filter(|&(c, r)| unsafe { hex_in_game(c, r) } != 0)
        .collect()
}

fn on(g: &Grid, h: (u8, u8)) -> u8 {
    g[h.1 as usize][h.0 as usize]
}

#[test]
fn a_step_costs_what_the_table_says() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: reads tables that do not change, and calls under LOCK.
    let (tr, ro, sm, bi, cr) = unsafe { (terrain, roads, small_rivers, big_rivers, crossings) };
    unsafe { rules_init() };
    // The dearest step of each kind. A way around can make some cheaper.
    let mut most: HashMap<String, u8> = HashMap::new();
    for h in hexes() {
        two_units(h, None);
        let costs = cavalry_costs();
        for d in 0..6 {
            let Some(n) = step(h.0, h.1, d).filter(|&n| on(&tr, n) != 5) else {
                continue;
            };
            let has = |g: &Grid| on(g, h) >> d & 1 == 1;
            let kind = if has(&bi) {
                if has(&cr) { "crossing" } else { "big river" }.to_string()
            } else if has(&ro) {
                if has(&sm) { "bridge" } else { "road" }.to_string()
            } else {
                let t = ["plain", "forest", "hill", "mountain", "town"][on(&tr, n) as usize];
                format!("{t}{}", if has(&sm) { " over a river" } else { "" })
            };
            let c = most.entry(kind).or_default();
            *c = on(&costs, n).max(*c);
        }
    }
    println!("{most:?}");
    for (kind, cost) in [
        ("road", 1),
        ("plain", 2),
        ("forest", 3),
        ("hill", 3),
        ("mountain", 4),
        ("plain over a river", 4),
        ("crossing", 12),
        ("big river", NONE),
    ] {
        assert_eq!(most.get(kind), Some(&cost), "{kind}");
    }
    assert!(most.get("bridge").is_none_or(|&c| c == 1));
}

#[test]
fn an_enemy_holds_the_hexes_around_it_but_not_over_a_big_river() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe { rules_init() };
    let bi = unsafe { big_rivers };
    let cr = unsafe { crossings };
    // The enemy in the way makes hexes behind it farther, or too far.
    two_units((11, 10), None);
    let free = cavalry_costs();
    two_units((11, 10), Some((9, 10)));
    let held = cavalry_costs();
    let behind = hexes()
        .into_iter()
        .filter(|&h| h != (9, 10) && on(&held, h) > on(&free, h))
        .count();
    assert!(behind >= 3, "the enemy held up only {behind} hexes");
    // An enemy on the other bank, away from a crossing, changes nothing.
    let mut tried = 0;
    for e in hexes() {
        if on(&free, e) != NONE || on(&cr, e) != 0 || on(&bi, e) == 0 {
            continue;
        }
        for d in 0..6 {
            let Some(h) = step(e.0, e.1, d) else { continue };
            if on(&bi, e) >> d & 1 == 0 || unsafe { hex_in_game(h.0, h.1) } == 0 {
                continue;
            }
            // The cavalry on the bank, with no other way to the enemy.
            two_units(h, None);
            let a = cavalry_costs();
            if on(&a, e) != NONE
                || (0..6).any(|k| {
                    on(&bi, e) >> k & 1 == 0 && step(e.0, e.1, k).is_some_and(|n| on(&a, n) != NONE)
                })
            {
                continue;
            }
            two_units(h, Some(e));
            assert_eq!(cavalry_costs(), a, "{h:?} with an enemy on {e:?}");
            tried += 1;
        }
    }
    assert!(tried > 3, "only {tried} places on the banks");
}

#[test]
fn a_march_takes_the_places_on_its_way_and_a_short_one_costs_one_rest() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        // Somewhere a march goes through Rašuljača, at 5,9, to another hex.
        let through = hexes().into_iter().any(|h| {
            rules_init();
            two_units(h, None);
            march_find(KONJ as u8);
            let ends: Vec<_> = hexes()
                .into_iter()
                .filter(|&(c, r)| march_can(c, r) != 0)
                .collect();
            ends.into_iter().any(|to| {
                rules_init();
                two_units(h, None);
                march_find(KONJ as u8);
                let before = side_points(SERBIA);
                let n = march_go(KONJ as u8, to.0, to.1) as usize;
                let way: Vec<(u8, u8)> = (0..n)
                    .map(|k| ((*addr_of!(path_col))[k], (*addr_of!(path_row))[k]))
                    .collect();
                let passed = way[..n - 1].contains(&(5, 9));
                if passed {
                    assert!(side_points(SERBIA) >= before + 10);
                }
                passed
            })
        });
        assert!(through, "no march goes through Rašuljača");
        for (rest, after) in [(9, 8), (1, 0), (0, 0)] {
            rules_init();
            two_units((10, 10), None);
            set_unit(KONJ, |u| u.rest = rest);
            march_find(KONJ as u8);
            assert!(march_go(KONJ as u8, 9, 10) > 0);
            assert_eq!(all_units()[KONJ].rest, after);
        }
    }
}

#[test]
fn reinforcements_wait_for_room_and_take_their_place() {
    let _l = LOCK.lock().unwrap();
    // SAFETY: calls into the rules under LOCK.
    unsafe {
        rules_init();
        let waiting = || (22..26).filter(|&i| all_units()[i].on_map == 0).count();
        // The next turn is the morning of day 3, when two divisions come to
        // 11,3. Their hex and its bank are full.
        turn = 5;
        let bank: Vec<(u8, u8)> = (0..6)
            .filter(|d| on(&big_rivers, (11, 3)) >> d & 1 == 0)
            .filter_map(|d| step(11, 3, d))
            .filter(|&(c, r)| hex_in_game(c, r) != 0)
            .chain([(11, 3)])
            .collect();
        assert!(bank.len() <= 12);
        for (i, h) in bank.iter().enumerate() {
            set_unit(i, |u| {
                (u.on_map, u.arrived, u.col, u.row) = (1, 1, h.0, h.1)
            });
        }
        turn_end();
        turn_end();
        assert_eq!((turn, side), (6, SERBIA));
        assert_eq!(
            waiting(),
            4,
            "they do not come in the turn of the other side"
        );
        turn_end();
        assert_eq!(waiting(), 4, "there is no room");
        for i in 0..bank.len() {
            set_unit(i, |u| u.on_map = 0);
        }
        turn_end();
        turn_end();
        assert_eq!((turn, side), (7, AUSTRIA));
        assert!(waiting() <= 2, "they came a turn later");
        for u in &all_units()[22..26] {
            assert!(u.on_map == 0 || bank.contains(&(u.col, u.row)));
        }
        // A unit that comes to Šabac takes it back.
        rules_init();
        let before = side_points(AUSTRIA);
        set_unit(KONJ, |u| (u.col, u.row) = (11, 4));
        set_unit(INF44, |u| (u.on_map, u.arrived) = (0, 0));
        march_find(KONJ as u8);
        assert!(march_go(KONJ as u8, 12, 4) > 0);
        assert_eq!(side_points(AUSTRIA), before - 20);
        set_unit(KONJ, |u| u.on_map = 0);
        turn_end();
        assert_eq!(side_points(AUSTRIA), before, "Šabac is Austrian again");
    }
}
