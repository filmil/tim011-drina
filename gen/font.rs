// SPDX-License-Identifier: Apache-2.0

//! Reads `data/font.txt`: letters of 8 by 8 pixels.

/// A letter: its character and 8 rows, with the leftmost pixel in bit 7.
#[derive(Clone, Debug)]
pub struct Glyph {
    pub ch: char,
    pub rows: [u8; 8],
}

pub struct Font {
    pub glyphs: Vec<Glyph>,
}

/// The code of the end of a text, and of a new line in it.
pub const END: u8 = 0xff;
pub const NEWLINE: u8 = 0xfe;

impl Font {
    pub fn parse(text: &str) -> Result<Font, String> {
        let mut glyphs = Vec::new();
        let mut lines = text.lines().enumerate();
        while let Some((n, line)) = lines.next() {
            let Some(rest) = line.strip_prefix("glyph U+") else {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                return Err(format!("font.txt line {}: {line}", n + 1));
            };
            let code = rest.split_whitespace().next().unwrap_or("");
            let ch = u32::from_str_radix(code, 16)
                .ok()
                .and_then(char::from_u32)
                .ok_or_else(|| format!("font.txt line {}: code {code}", n + 1))?;
            let mut rows = [0u8; 8];
            for row in &mut rows {
                let (k, l) = lines.next().ok_or("font.txt ends in a letter")?;
                if l.len() != 8 || l.chars().any(|c| c != '#' && c != '.') {
                    return Err(format!("font.txt line {}: {l}", k + 1));
                }
                *row = l.chars().fold(0, |a, c| a << 1 | (c == '#') as u8);
            }
            if glyphs.iter().any(|g: &Glyph| g.ch == ch) {
                return Err(format!("font.txt: {ch} twice"));
            }
            glyphs.push(Glyph { ch, rows });
        }
        // Codes from NEWLINE up are not letters.
        if glyphs.len() >= NEWLINE as usize {
            return Err(format!("font.txt has {} letters", glyphs.len()));
        }
        let f = Font { glyphs };
        // The game counts from the code of 0 to the code of a digit.
        let zero = f.code('0').ok_or("font.txt has no 0")?;
        for (k, d) in ('0'..='9').enumerate() {
            if f.code(d) != Some(zero + k as u8) {
                return Err("the digits of font.txt are not one after the other".into());
            }
        }
        Ok(f)
    }

    /// The code of a character: its place in the font.
    pub fn code(&self, ch: char) -> Option<u8> {
        self.glyphs.iter().position(|g| g.ch == ch).map(|i| i as u8)
    }

    /// A text as codes, or the characters that the font lacks.
    pub fn encode(&self, text: &str) -> Result<Vec<u8>, String> {
        text.chars()
            .map(|c| match c {
                '\n' => Ok(NEWLINE),
                c => self
                    .code(c)
                    .ok_or_else(|| format!("the font has no {c:?}, in {text:?}")),
            })
            .collect()
    }

    /// The pixels of a character, row by row.
    pub fn rows(&self, ch: char) -> Option<[u8; 8]> {
        self.glyphs.iter().find(|g| g.ch == ch).map(|g| g.rows)
    }
}

/// Breaks a text into lines of at most `width` characters, at spaces.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + word.chars().count() <= width => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> Font {
        Font::parse(include_str!("../data/font.txt")).unwrap()
    }

    #[test]
    fn has_the_serbian_alphabet_and_the_digits() {
        let f = font();
        for c in "АБВГДЂЕЖЗИЈКЛЉМНЊОПРСТЋУФХЦЧЏШ0123456789 .:".chars()
        {
            assert!(f.code(c).is_some(), "{c}");
        }
        assert!(f.glyphs.len() < NEWLINE as usize);
    }

    #[test]
    fn a_letter_has_its_pixels() {
        let f = font();
        assert_eq!(f.rows(' '), Some([0; 8]));
        let i = f.rows('!').unwrap();
        assert_eq!(i[0], 0b0011_0000);
        assert_eq!(i[5], 0);
    }

    #[test]
    fn wraps_at_spaces() {
        assert_eq!(
            wrap("КОМБИНОВАНА ДИВ. 1. БРИГАДА", 15),
            vec!["КОМБИНОВАНА", "ДИВ. 1. БРИГАДА"]
        );
        assert_eq!(wrap("АБ ВГ", 15), vec!["АБ ВГ"]);
    }
}
