// SPDX-License-Identifier: Apache-2.0

//! Turns the Intel HEX output of the linker into a memory image.
//!
//! ```text
//! ihx2bin IN.ihx OUT.bin BASE TOP
//! ```
//!
//! The image holds the bytes from BASE up to the last one the program
//! fills. BASE and TOP are hexadecimal; no byte may lie at TOP or above.

use std::process::ExitCode;

fn parse(text: &str) -> Result<Vec<(usize, Vec<u8>)>, String> {
    let mut out = Vec::new();
    let mut base = 0usize;
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let hex = line
            .strip_prefix(':')
            .ok_or_else(|| format!("line {}: no colon", n + 1))?;
        if hex.len() % 2 != 0 {
            return Err(format!("line {}: odd length", n + 1));
        }
        let bytes: Vec<u8> = (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16))
            .collect::<Result<_, _>>()
            .map_err(|e| format!("line {}: {e}", n + 1))?;
        if bytes.len() < 5 || bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)) != 0 {
            return Err(format!("line {}: bad record", n + 1));
        }
        let len = bytes[0] as usize;
        if bytes.len() != len + 5 {
            return Err(format!("line {}: wrong length", n + 1));
        }
        let addr = (bytes[1] as usize) << 8 | bytes[2] as usize;
        match bytes[3] {
            0 => out.push((base + addr, bytes[4..4 + len].to_vec())),
            1 => break,
            4 => base = ((bytes[4] as usize) << 8 | bytes[5] as usize) << 16,
            _ => {}
        }
    }
    Ok(out)
}

fn image(records: &[(usize, Vec<u8>)], base: usize, top: usize) -> Result<Vec<u8>, String> {
    let end = records
        .iter()
        .filter(|(_, d)| !d.is_empty())
        .map(|(a, d)| a + d.len())
        .max()
        .ok_or("no data")?;
    if end > top {
        return Err(format!("the program ends at {end:04x}h, above {top:04x}h"));
    }
    let mut out = vec![0u8; end.saturating_sub(base)];
    for (addr, data) in records {
        if data.is_empty() {
            continue;
        }
        if *addr < base {
            return Err(format!("data at {addr:04x}h, below {base:04x}h"));
        }
        out[addr - base..addr - base + data.len()].copy_from_slice(data);
    }
    Ok(out)
}

fn hex(s: &str) -> Result<usize, String> {
    usize::from_str_radix(s, 16).map_err(|e| format!("{s}: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("usage: ihx2bin IN.ihx OUT.bin BASE TOP");
        return ExitCode::FAILURE;
    }
    let result = (|| {
        let text = std::fs::read_to_string(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
        let img = image(&parse(&text)?, hex(&args[3])?, hex(&args[4])?)?;
        std::fs::write(&args[2], img).map_err(|e| format!("{}: {e}", args[2]))
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ihx2bin: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_the_bytes_from_the_base() {
        let r = parse(":0381000001020376\n:00000001FF\n").unwrap();
        assert_eq!(r, vec![(0x8100, vec![1, 2, 3])]);
        assert_eq!(image(&r, 0x80fe, 0x9000).unwrap(), vec![0, 0, 1, 2, 3]);
    }

    #[test]
    fn refuses_bytes_outside() {
        let r = vec![(0x100, vec![1, 2])];
        assert!(image(&r, 0x101, 0x1000).is_err());
        assert!(image(&r, 0x100, 0x101).is_err());
        assert!(parse(":0381000001020377\n").is_err(), "a bad sum");
    }
}
