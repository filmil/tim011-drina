// SPDX-License-Identifier: Apache-2.0

//! Reads `data/map.txt`: the terrain, the rivers, the crossings, the roads,
//! the places, the labels, the sources of supply and the units.

use std::collections::HashSet;

pub const COLUMNS: usize = 16;
pub const ROWS: usize = 17;

/// A hex as (column, row).
pub type Hex = (usize, usize);

/// The six directions, in the order of the bits of the edge masks.
pub const E: usize = 0;
pub const NE: usize = 1;
pub const NW: usize = 2;
pub const W: usize = 3;
pub const SW: usize = 4;
pub const SE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Plain,
    Forest,
    Hill,
    Mountain,
    Town,
    Outside,
}

impl Terrain {
    fn from_char(c: char) -> Option<Terrain> {
        Some(match c {
            '.' => Terrain::Plain,
            'f' => Terrain::Forest,
            'h' => Terrain::Hill,
            'm' => Terrain::Mountain,
            't' => Terrain::Town,
            '-' => Terrain::Outside,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub struct River {
    pub name: String,
    pub big: bool,
    pub points: Vec<(i32, i32)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaceKind {
    Town,
    Height,
}

#[derive(Clone, Debug)]
pub struct Place {
    pub kind: PlaceKind,
    pub hex: Hex,
    pub points: u8,
    pub serbian: bool,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Label {
    pub x: i32,
    pub y: i32,
    pub spacing: i32,
    pub down: bool,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Infantry,
    Cavalry,
    Guns,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub serbian: bool,
    pub id: String,
    pub kind: Kind,
    pub hex: Hex,
    /// The turn in which it appears, counted from 0: day 1 morning.
    pub when: u8,
    pub strength: u8,
    pub guns: u8,
    pub morale: u8,
    pub rest: u8,
    pub ammunition: u8,
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct Map {
    pub terrain: Vec<Vec<Option<Terrain>>>,
    pub rivers: Vec<River>,
    pub crossings: Vec<(Hex, Hex)>,
    pub roads: Vec<Vec<Hex>>,
    pub places: Vec<Place>,
    pub labels: Vec<Label>,
    pub sources: Vec<(bool, Hex)>,
    pub units: Vec<Unit>,
}

/// The pixel at the center of a hex.
pub fn center((c, r): Hex) -> (i32, i32) {
    let x = 24 * c as i32 + 12 + if r % 2 == 1 { 12 } else { 0 };
    (x, 14 * r as i32 + 9)
}

/// The neighbor of a hex in a direction, if it is on the grid.
pub fn neighbor((c, r): Hex, d: usize) -> Option<Hex> {
    let odd = r % 2 == 1;
    let (dc, dr): (i32, i32) = match (d, odd) {
        (E, _) => (1, 0),
        (W, _) => (-1, 0),
        (NE, false) | (SE, false) => (0, if d == NE { -1 } else { 1 }),
        (NW, false) | (SW, false) => (-1, if d == NW { -1 } else { 1 }),
        (NE, true) | (SE, true) => (1, if d == NE { -1 } else { 1 }),
        (NW, true) | (SW, true) => (0, if d == NW { -1 } else { 1 }),
        _ => unreachable!("direction {d}"),
    };
    let (nc, nr) = (c as i32 + dc, r as i32 + dr);
    if nc < 0 || nr < 0 || nr >= ROWS as i32 || nc >= COLUMNS as i32 {
        return None;
    }
    Some((nc as usize, nr as usize))
}

/// The direction from a hex to its neighbor.
pub fn direction(a: Hex, b: Hex) -> Option<usize> {
    (0..6).find(|&d| neighbor(a, d) == Some(b))
}

/// Whether two segments cross. Touching counts as crossing once.
fn cross(a: (i32, i32), b: (i32, i32), p: (i32, i32), q: (i32, i32)) -> bool {
    fn orient(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> i64 {
        let v = (b.0 - a.0) as i64 * (c.1 - a.1) as i64 - (b.1 - a.1) as i64 * (c.0 - a.0) as i64;
        v.signum()
    }
    let (d1, d2) = (orient(a, b, p), orient(a, b, q));
    let (d3, d4) = (orient(p, q, a), orient(p, q, b));
    // A point of the river that lies on the line counts for the segment
    // that leaves it, so that a river through a point is counted once.
    let straddle = |x: i64, y: i64| (x >= 0) != (y >= 0);
    straddle(d1, d2) && d3 * d4 <= 0 && !(d3 == 0 && d4 == 0)
}

impl Map {
    pub fn parse(text: &str) -> Result<Map, String> {
        let mut m = Map::default();
        let mut lines = text.lines().enumerate().peekable();
        while let Some((n, line)) = lines.next() {
            let err = |e: String| format!("map.txt line {}: {e}", n + 1);
            let line = line.trim_end();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, rest) = line.split_once(' ').unwrap_or((line, ""));
            let words: Vec<&str> = rest.split_whitespace().collect();
            match key {
                "terrain" => {
                    for (k, line) in lines.by_ref() {
                        let line = line.trim_end();
                        if line == "end" {
                            break;
                        }
                        let row: Vec<Option<Terrain>> =
                            line.chars().map(Terrain::from_char).collect();
                        if row.len() != COLUMNS || row.iter().any(Option::is_none) {
                            return Err(format!("map.txt line {}: a bad row of terrain", k + 1));
                        }
                        m.terrain.push(row);
                    }
                    if m.terrain.len() != ROWS {
                        return Err(err(format!("{} rows of terrain", m.terrain.len())));
                    }
                }
                "river" => {
                    let points = words[2..]
                        .iter()
                        .map(|w| pair(w).map(|(x, y)| (x as i32, y as i32)))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(err)?;
                    m.rivers.push(River {
                        name: words[0].to_string(),
                        big: words[1] == "big",
                        points,
                    });
                }
                "crossing" => m
                    .crossings
                    .push((hex(words[0]).map_err(err)?, hex(words[1]).map_err(err)?)),
                "road" => m.roads.push(
                    words
                        .iter()
                        .map(|w| hex(w))
                        .collect::<Result<_, _>>()
                        .map_err(err)?,
                ),
                "place" => {
                    let name = words[4..].join(" ");
                    m.places.push(Place {
                        kind: match words[0] {
                            "town" => PlaceKind::Town,
                            "height" => PlaceKind::Height,
                            k => return Err(err(format!("place kind {k}"))),
                        },
                        hex: hex(words[1]).map_err(err)?,
                        points: num(words[2]).map_err(err)?,
                        serbian: words[3] == "s",
                        name,
                    });
                }
                "label" | "vlabel" => m.labels.push(Label {
                    x: num::<i32>(words[0]).map_err(err)?,
                    y: num::<i32>(words[1]).map_err(err)?,
                    spacing: num::<i32>(words[2]).map_err(err)?,
                    down: key == "vlabel",
                    text: words[3..].join(" "),
                }),
                "source" => m
                    .sources
                    .push((words[0] == "s", hex(words[1]).map_err(err)?)),
                "unit" => {
                    let when = words[4];
                    let (day, turn) = when.split_at(when.len() - 1);
                    let day: u8 = num(day).map_err(err)?;
                    let turn = "man"
                        .find(turn)
                        .ok_or_else(|| err(format!("turn {turn}")))?
                        as u8;
                    m.units.push(Unit {
                        serbian: words[0] == "s",
                        id: words[1].to_string(),
                        kind: match words[2] {
                            "inf" => Kind::Infantry,
                            "cav" => Kind::Cavalry,
                            "gun" => Kind::Guns,
                            k => return Err(err(format!("unit kind {k}"))),
                        },
                        hex: hex(words[3]).map_err(err)?,
                        when: (day - 1) * 3 + turn,
                        strength: num(words[5]).map_err(err)?,
                        guns: num(words[6]).map_err(err)?,
                        morale: num(words[7]).map_err(err)?,
                        rest: num(words[8]).map_err(err)?,
                        ammunition: num(words[9]).map_err(err)?,
                        name: words[10..].join(" "),
                    });
                }
                k => return Err(err(format!("unknown keyword {k}"))),
            }
        }
        Ok(m)
    }

    pub fn terrain(&self, (c, r): Hex) -> Terrain {
        self.terrain[r][c].unwrap_or(Terrain::Outside)
    }

    /// Whether a hex is part of the game.
    pub fn in_game(&self, h: Hex) -> bool {
        h.0 < COLUMNS && h.1 < ROWS && self.terrain(h) != Terrain::Outside
    }

    /// The rivers between a hex and its neighbor, as (small, big).
    pub fn rivers_between(&self, a: Hex, b: Hex) -> (bool, bool) {
        let (ca, cb) = (center(a), center(b));
        let mut small = false;
        let mut big = false;
        for r in &self.rivers {
            let n = r
                .points
                .windows(2)
                .filter(|s| cross(ca, cb, s[0], s[1]))
                .count();
            if n % 2 == 1 {
                if r.big {
                    big = true;
                } else {
                    small = true;
                }
            }
        }
        (small, big)
    }

    /// The edges of a hex with a road, as a mask of directions.
    pub fn road_mask(&self, h: Hex) -> u8 {
        let mut mask = 0;
        for road in &self.roads {
            for w in road.windows(2) {
                if let Some(d) = direction(w[0], w[1]).filter(|_| w[0] == h) {
                    mask |= 1 << d;
                }
                if let Some(d) = direction(w[1], w[0]).filter(|_| w[1] == h) {
                    mask |= 1 << d;
                }
            }
        }
        mask
    }

    /// The edges of a hex with a river, as masks of directions (small, big).
    pub fn river_masks(&self, h: Hex) -> (u8, u8) {
        let (mut small, mut big) = (0, 0);
        for d in 0..6 {
            if let Some(n) = neighbor(h, d) {
                let (s, b) = self.rivers_between(h, n);
                small |= (s as u8) << d;
                big |= (b as u8) << d;
            }
        }
        (small, big)
    }

    /// The edges of a hex with a crossing over a big river.
    pub fn crossing_mask(&self, h: Hex) -> u8 {
        let mut mask = 0;
        for &(a, b) in &self.crossings {
            if a == h {
                mask |= direction(a, b).map_or(0, |d| 1 << d);
            }
            if b == h {
                mask |= direction(b, a).map_or(0, |d| 1 << d);
            }
        }
        mask
    }

    /// The hexes that can be reached from `start` over edges without a big
    /// river, and over the crossings if `crossings` is set.
    pub fn reach(&self, start: Hex, crossings: bool) -> HashSet<Hex> {
        let mut seen = HashSet::from([start]);
        let mut todo = vec![start];
        while let Some(h) = todo.pop() {
            let (_, big) = self.river_masks(h);
            let open = !big | if crossings { self.crossing_mask(h) } else { 0 };
            for d in 0..6 {
                if open & (1 << d) == 0 {
                    continue;
                }
                if let Some(n) = neighbor(h, d).filter(|&n| self.in_game(n)) {
                    if seen.insert(n) {
                        todo.push(n);
                    }
                }
            }
        }
        seen
    }

    /// Checks what the rules need of the map: roads from neighbor to
    /// neighbor and never over a big river, crossings over a big river,
    /// every hex reachable over the crossings, heights on hills and
    /// mountains, towns on towns, and units on hexes of the game, no two on
    /// one hex at the start.
    pub fn check(&self) -> Result<(), String> {
        for road in &self.roads {
            for w in road.windows(2) {
                if direction(w[0], w[1]).is_none() || !self.in_game(w[0]) || !self.in_game(w[1]) {
                    return Err(format!(
                        "a road from {:?} to {:?}, which are not neighbors in the game",
                        w[0], w[1]
                    ));
                }
                if self.rivers_between(w[0], w[1]).1 {
                    return Err(format!(
                        "the road from {:?} to {:?} crosses a big river",
                        w[0], w[1]
                    ));
                }
            }
        }
        for &(a, b) in &self.crossings {
            if direction(a, b).is_none() || !self.rivers_between(a, b).1 {
                return Err(format!("the crossing {a:?} {b:?} is not over a big river"));
            }
        }
        let start = self.hexes().next().ok_or("no hexes")?;
        let all = self.reach(start, true);
        if let Some(h) = self.hexes().find(|h| !all.contains(h)) {
            return Err(format!("no way to {h:?}"));
        }
        for p in &self.places {
            let t = self.terrain(p.hex);
            let ok = match p.kind {
                PlaceKind::Town => t == Terrain::Town,
                PlaceKind::Height => matches!(t, Terrain::Hill | Terrain::Mountain),
            };
            if !ok {
                return Err(format!("{} is on {t:?}", p.name));
            }
        }
        let mut seen = HashSet::new();
        for u in &self.units {
            if !self.in_game(u.hex) {
                return Err(format!("{} is outside of the game", u.id));
            }
            if u.when == 0 && !seen.insert(u.hex) {
                return Err(format!("{} starts on an occupied hex", u.id));
            }
        }
        for (_, h) in &self.sources {
            if !self.in_game(*h) {
                return Err(format!("a source at {h:?} is outside of the game"));
            }
        }
        Ok(())
    }

    /// Every hex of the game.
    pub fn hexes(&self) -> impl Iterator<Item = Hex> + '_ {
        (0..ROWS)
            .flat_map(|r| (0..COLUMNS).map(move |c| (c, r)))
            .filter(|&h| self.in_game(h))
    }
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("not a number: {s}"))
}

fn pair(s: &str) -> Result<(i64, i64), String> {
    let (a, b) = s
        .split_once(',')
        .ok_or_else(|| format!("not a pair: {s}"))?;
    Ok((num(a)?, num(b)?))
}

fn hex(s: &str) -> Result<Hex, String> {
    let (c, r) = pair(s)?;
    if c < 0 || r < 0 || c as usize >= COLUMNS || r as usize >= ROWS {
        return Err(format!("not on the map: {s}"));
    }
    Ok((c as usize, r as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> Map {
        Map::parse(include_str!("../data/map.txt")).unwrap()
    }

    #[test]
    fn the_map_passes_its_checks() {
        map().check().unwrap();
    }

    #[test]
    fn the_checks_find_faults() {
        let mut m = map();
        m.roads.push(vec![(12, 4), (11, 3)]);
        assert!(m.check().unwrap_err().contains("crosses a big river"));
        let mut m = map();
        m.crossings.clear();
        assert!(m.check().unwrap_err().contains("no way"));
        let mut m = map();
        m.units[1].hex = m.units[0].hex;
        assert!(m.check().unwrap_err().contains("occupied"));
    }

    #[test]
    fn neighbors_are_mutual_and_one_hex_apart() {
        for r in 0..ROWS {
            for c in 0..COLUMNS {
                for d in 0..6 {
                    if let Some(n) = neighbor((c, r), d) {
                        assert_eq!(neighbor(n, (d + 3) % 6), Some((c, r)));
                        let (a, b) = (center((c, r)), center(n));
                        let (dx, dy) = (a.0 - b.0, a.1 - b.1);
                        assert!(dx.abs() + dy.abs() <= 26, "{:?} {d}", (c, r));
                    }
                }
            }
        }
    }

    #[test]
    fn every_hex_and_place_is_in_the_game() {
        let m = map();
        // The last hex of an odd row is always outside of the game.
        assert!((1..ROWS).step_by(2).all(|r| !m.in_game((15, r))));
        assert!(m.hexes().count() > 200);
        for p in &m.places {
            let t = m.terrain(p.hex);
            match p.kind {
                PlaceKind::Town => assert_eq!(t, Terrain::Town, "{}", p.name),
                PlaceKind::Height => {
                    assert!(matches!(t, Terrain::Hill | Terrain::Mountain), "{}", p.name)
                }
            }
        }
        for u in &m.units {
            assert!(m.in_game(u.hex), "{}", u.id);
        }
        for (_, h) in &m.sources {
            assert!(m.in_game(*h));
        }
    }

    #[test]
    fn roads_go_over_neighbors_and_not_over_a_big_river() {
        let m = map();
        for road in &m.roads {
            for w in road.windows(2) {
                assert!(
                    direction(w[0], w[1]).is_some(),
                    "{:?} and {:?} are not neighbors",
                    w[0],
                    w[1]
                );
                assert!(m.in_game(w[0]) && m.in_game(w[1]));
                assert!(
                    !m.rivers_between(w[0], w[1]).1,
                    "the road from {:?} to {:?} crosses a big river",
                    w[0],
                    w[1]
                );
            }
        }
    }

    #[test]
    fn the_crossings_are_the_only_ways_over_the_big_rivers() {
        let m = map();
        let serbia = m.reach((15, 8), false);
        for &(a, b) in &m.crossings {
            assert!(
                direction(a, b).is_some(),
                "{a:?} and {b:?} are not neighbors"
            );
            assert!(
                m.rivers_between(a, b).1,
                "no big river between {a:?} and {b:?}"
            );
            assert_ne!(serbia.contains(&a), serbia.contains(&b), "{a:?} {b:?}");
        }
        // Without the crossings the far banks cannot be reached; with them,
        // every hex can.
        assert!(serbia.len() < m.hexes().count());
        let all = m.reach((15, 8), true);
        let cut: Vec<Hex> = m.hexes().filter(|h| !all.contains(h)).collect();
        assert!(cut.is_empty(), "no way to {cut:?}");
    }

    #[test]
    fn no_two_units_start_on_one_hex() {
        let m = map();
        let mut seen = HashSet::new();
        for u in m.units.iter().filter(|u| u.when == 0) {
            assert!(seen.insert(u.hex), "{} starts on an occupied hex", u.id);
        }
        let ids: HashSet<_> = m.units.iter().map(|u| &u.id).collect();
        assert_eq!(ids.len(), m.units.len(), "unit ids are unique");
    }

    #[test]
    fn each_side_has_its_sources_on_its_bank() {
        let m = map();
        let serbia = m.reach((15, 8), false);
        for &(serbian, h) in &m.sources {
            assert_eq!(serbia.contains(&h), serbian, "{h:?}");
        }
    }

    #[test]
    fn a_river_counts_where_it_crosses() {
        let m = Map {
            rivers: vec![River {
                name: "x".into(),
                big: false,
                points: vec![(48, 0), (48, 100)],
            }],
            ..Map::default()
        };
        // Centers at x 36 and 60 in row 0.
        assert_eq!(m.rivers_between((1, 0), (2, 0)), (true, false));
        assert_eq!(m.rivers_between((0, 0), (1, 0)), (false, false));
    }
}
