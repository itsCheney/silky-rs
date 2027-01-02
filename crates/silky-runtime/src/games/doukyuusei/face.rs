//! Faces that change while a voice line plays (`Game.35`), read from the
//! executable and the files.
//!
//! A `.vo` file is a count (i32) and that many entries of four i32: the
//! time in milliseconds from the start of the line, then the group and index of the
//! `Anime` program to start (none for a group of -1), then a number that
//! is -1 in every file of the game.

/// One change: milliseconds into the line, program group and index.
pub type Change = (u32, i32, i32);

const ENTRY: usize = 16;

/// The changes of a `.vo` file, in the order of the file.
pub fn parse(bytes: &[u8]) -> Vec<Change> {
    let int = |at: usize| {
        let b = bytes.get(at..at + 4)?;
        Some(i32::from_le_bytes(b.try_into().ok()?))
    };
    let count = int(0).unwrap_or(0).max(0) as usize;
    (0..count)
        .map_while(|i| {
            let at = 4 + i * ENTRY;
            Some((int(at)?.max(0) as u32, int(at + 4)?, int(at + 8)?))
        })
        .filter(|&(_, group, _)| group >= 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes() {
        let file: Vec<u8> = [2, 2240, 0, 1, -1, 3000, -1, 0, -1]
            .iter()
            .flat_map(|v: &i32| v.to_le_bytes())
            .collect();
        assert_eq!(parse(&file), vec![(2240, 0, 1)]);
        assert!(parse(&file[..10]).is_empty());
    }
}
