// SPDX-License-Identifier: Apache-2.0

//! Makes the game's diskette: the boot sector in the first sector, then the
//! picture of the map, then the game.
//!
//! ```text
//! mkdisk BOOT.bin PICTURE.bin GAME.bin OUT.img
//! ```
//!
//! The diskette has 80 cylinders with 2 heads and 5 sectors of 1024 bytes.
//! The image file holds the sectors in the order cylinder, head, sector,
//! which is also the order in which the boot sector reads them. The picture
//! and the game each begin on a sector of their own. The boot sector learns
//! from its bytes 2 and 3 how many sectors the game fills, and from bytes 4
//! and 5 how many the picture fills.

use std::process::ExitCode;

const SECTOR: usize = 1024;
const IMAGE: usize = 80 * 2 * 5 * SECTOR;
/// What a freshly formatted sector holds.
const FILLER: u8 = 0xe5;
/// Where the boot sector keeps the counts of sectors.
const GAME_COUNT_AT: usize = 2;
const PICTURE_COUNT_AT: usize = 4;
/// The boot sector loads the picture and then the game in whole sectors
/// from 100h, and keeps itself at FC00h, so at most 62 sectors fit.
const MOST: usize = 62 * SECTOR;
/// The picture is the whole video memory.
const PICTURE: usize = 32 * SECTOR;

fn disk(boot: &[u8], picture: &[u8], game: &[u8]) -> Result<Vec<u8>, String> {
    if boot.len() > SECTOR {
        return Err(format!("the boot sector has {} bytes", boot.len()));
    }
    if boot.len() < PICTURE_COUNT_AT + 2 {
        return Err("the boot sector is too short".into());
    }
    if picture.len() != PICTURE {
        return Err(format!("the picture has {} bytes", picture.len()));
    }
    if game.is_empty() || game.len() > MOST {
        return Err(format!("the game has {} bytes", game.len()));
    }
    let mut img = vec![FILLER; IMAGE];
    img[..boot.len()].copy_from_slice(boot);
    let mut at = SECTOR;
    for (data, count_at) in [(picture, PICTURE_COUNT_AT), (game, GAME_COUNT_AT)] {
        let sectors = data.len().div_ceil(SECTOR);
        img[count_at] = sectors as u8;
        img[count_at + 1] = (sectors >> 8) as u8;
        img[at..at + data.len()].copy_from_slice(data);
        at += sectors * SECTOR;
    }
    Ok(img)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("usage: mkdisk BOOT.bin PICTURE.bin GAME.bin OUT.img");
        return ExitCode::FAILURE;
    }
    let read = |p: &String| std::fs::read(p).map_err(|e| format!("{p}: {e}"));
    let result = (|| {
        let img = disk(&read(&args[1])?, &read(&args[2])?, &read(&args[3])?)?;
        std::fs::write(&args[4], img).map_err(|e| format!("{}: {e}", args[4]))
    })();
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
    fn the_picture_and_the_game_follow_the_boot_sector() {
        let pic = vec![9; PICTURE];
        let img = disk(&[0x18, 0x04, 0, 0, 0, 0, 0x76], &pic, &[7; 2049]).unwrap();
        assert_eq!(img.len(), IMAGE);
        assert_eq!(&img[..7], &[0x18, 0x04, 3, 0, 32, 0, 0x76]);
        assert_eq!(img[7], FILLER);
        assert_eq!(img[SECTOR], 9);
        assert_eq!(img[SECTOR + PICTURE - 1], 9);
        let game = SECTOR + PICTURE;
        assert_eq!(img[game], 7);
        assert_eq!(img[game + 2048], 7);
        assert_eq!(img[game + 2049], FILLER);
    }

    #[test]
    fn refuses_what_does_not_fit() {
        let pic = vec![0; PICTURE];
        assert!(disk(&[0; SECTOR + 1], &pic, &[1]).is_err());
        assert!(disk(&[0; 6], &pic, &vec![1; MOST + 1]).is_err());
        assert!(disk(&[0; 6], &pic, &[]).is_err());
        assert!(disk(&[0; 6], &[0; 10], &[1]).is_err());
    }
}
