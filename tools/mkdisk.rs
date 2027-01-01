// SPDX-License-Identifier: Apache-2.0

//! Makes the game's diskette: the boot sector in the first sector, and the
//! game right after it.
//!
//! ```text
//! mkdisk BOOT.bin GAME.bin OUT.img
//! ```
//!
//! The diskette has 80 cylinders with 2 heads and 5 sectors of 1024 bytes.
//! The image file holds the sectors in the order cylinder, head, sector,
//! which is also the order in which the boot sector reads them. The boot
//! sector learns from its bytes 2 and 3 how many sectors the game fills.

use std::process::ExitCode;

const SECTOR: usize = 1024;
const IMAGE: usize = 80 * 2 * 5 * SECTOR;
/// What a freshly formatted sector holds.
const FILLER: u8 = 0xe5;
/// Where the boot sector keeps the count of game sectors.
const COUNT_AT: usize = 2;
/// The boot sector loads the game in whole sectors from 100h and keeps
/// itself at FC00h, so at most 62 sectors fit.
const GAME_MAX: usize = 62 * SECTOR;

fn disk(boot: &[u8], game: &[u8]) -> Result<Vec<u8>, String> {
    if boot.len() > SECTOR {
        return Err(format!("the boot sector has {} bytes", boot.len()));
    }
    if boot.len() < COUNT_AT + 2 {
        return Err("the boot sector is too short".into());
    }
    if game.is_empty() || game.len() > GAME_MAX {
        return Err(format!("the game has {} bytes", game.len()));
    }
    let sectors = game.len().div_ceil(SECTOR);
    let mut img = vec![FILLER; IMAGE];
    img[..boot.len()].copy_from_slice(boot);
    img[COUNT_AT] = sectors as u8;
    img[COUNT_AT + 1] = (sectors >> 8) as u8;
    img[SECTOR..SECTOR + game.len()].copy_from_slice(game);
    Ok(img)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: mkdisk BOOT.bin GAME.bin OUT.img");
        return ExitCode::FAILURE;
    }
    let read = |p: &String| std::fs::read(p).map_err(|e| format!("{p}: {e}"));
    let result = read(&args[1])
        .and_then(|boot| disk(&boot, &read(&args[2])?))
        .and_then(|img| std::fs::write(&args[3], img).map_err(|e| format!("{}: {e}", args[3])));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("mkdisk: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_follows_the_boot_sector() {
        let img = disk(&[0x18, 0x02, 0, 0, 0x76], &[7; 2049]).unwrap();
        assert_eq!(img.len(), IMAGE);
        assert_eq!(&img[..5], &[0x18, 0x02, 3, 0, 0x76]);
        assert_eq!(img[5], FILLER);
        assert_eq!(img[SECTOR], 7);
        assert_eq!(img[SECTOR + 2048], 7);
        assert_eq!(img[SECTOR + 2049], FILLER);
    }

    #[test]
    fn refuses_what_does_not_fit() {
        assert!(disk(&[0; SECTOR + 1], &[1]).is_err());
        assert!(disk(&[0; 4], &vec![1; GAME_MAX + 1]).is_err());
        assert!(disk(&[0; 4], &[]).is_err());
    }
}
