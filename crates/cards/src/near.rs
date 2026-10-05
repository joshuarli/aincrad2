//! How alike two pieces of prose are, so that a description written once and reused with
//! the nouns changed can be refused.
//!
//! The measure is the one the pack's authors held their texts to: find the longest run
//! of characters the two share, then the longest shared runs to its left and to its
//! right, and so on; twice the characters matched, over the length of both, is the
//! likeness. Everything is counted in whole characters and compared in permille.

use std::collections::BTreeMap;

/// A text made ready to be compared with many others: its characters in lower case,
/// each as its index in the alphabet of everything being compared.
pub struct Text {
    letters: Vec<u16>,
    /// For each letter of the alphabet, one bit for every place this text has it.
    places: Vec<u64>,
    words: usize,
}

/// Every text of a set, made ready against one alphabet.
pub fn prepare(texts: &[&str]) -> Vec<Text> {
    let mut alphabet: BTreeMap<char, u16> = BTreeMap::new();
    let lowered: Vec<Vec<char>> = texts.iter().map(|text| text.chars().flat_map(char::to_lowercase).collect()).collect();
    for letter in lowered.iter().flatten() {
        let next = u16::try_from(alphabet.len()).expect("fewer distinct characters than a u16 counts");
        alphabet.entry(*letter).or_insert(next);
    }
    lowered.iter().map(|text| {
        let letters: Vec<u16> = text.iter().map(|letter| alphabet[letter]).collect();
        let words = letters.len().div_ceil(64).max(1);
        let mut places = vec![0u64; alphabet.len() * words];
        for (at, letter) in letters.iter().enumerate() { places[usize::from(*letter) * words + at / 64] |= 1 << (at % 64); }
        Text { letters, places, words }
    }).collect()
}

/// The most characters two texts could match: the length of their longest common
/// subsequence. Matched runs never cross, so they are one such subsequence, and this
/// costs a few machine words a character where finding the runs costs a table.
fn most(a: &Text, b: &Text) -> usize {
    // One bit for each character of `b`, cleared as the subsequence grows past it.
    let mut row = vec![u64::MAX; b.words];
    for letter in &a.letters {
        let places = &b.places[usize::from(*letter) * b.words..][..b.words];
        let mut carry = false;
        for (word, place) in row.iter_mut().zip(places) {
            let met = *word & place;
            let (sum, first) = word.overflowing_add(met);
            let (sum, second) = sum.overflowing_add(u64::from(carry));
            carry = first || second;
            *word = sum | (*word & !met);
        }
    }
    row.iter().map(|word| word.count_zeros() as usize).sum()
}

/// The longest run `a[..]` and `b[..]` share within the two ranges, as where it starts in
/// each and how long it is: the earliest in `a`, and of those the earliest in `b`.
fn longest(a: &[u16], b: &[u16], lengths: &mut [usize]) -> (usize, usize, usize) {
    let mut best = (0, 0, 0);
    lengths[..=b.len()].fill(0);
    for (i, letter) in a.iter().enumerate() {
        // Right to left, so each cell still holds the row above when the one after it reads it.
        for j in (0..b.len()).rev() {
            lengths[j + 1] = if b[j] == *letter { lengths[j] + 1 } else { 0 };
        }
        for j in 0..b.len() {
            let run = lengths[j + 1];
            if run > best.2 { best = (i + 1 - run, j + 1 - run, run); }
        }
    }
    best
}

/// The characters two texts match, run by run.
fn matched(a: &[u16], b: &[u16]) -> usize {
    let mut lengths = vec![0; b.len() + 1];
    let mut waiting = vec![(0, a.len(), 0, b.len())];
    let mut total = 0;
    while let Some((a_from, a_to, b_from, b_to)) = waiting.pop() {
        let (i, j, run) = longest(&a[a_from..a_to], &b[b_from..b_to], &mut lengths);
        if run == 0 { continue; }
        total += run;
        let (i, j) = (a_from + i, b_from + j);
        if a_from < i && b_from < j { waiting.push((a_from, i, b_from, j)); }
        if i + run < a_to && j + run < b_to { waiting.push((i + run, a_to, j + run, b_to)); }
    }
    total
}

/// How alike two texts are, in permille, if that is at least `floor`; `None` below it.
/// Asking with a floor lets most pairs be dismissed by what they could match at most.
pub fn likeness(a: &Text, b: &Text, floor: usize) -> Option<usize> {
    let both = a.letters.len() + b.letters.len();
    if both == 0 { return None; }
    let reaches = |shared: usize| 2 * shared * 1000 >= floor * both;
    if !reaches(a.letters.len().min(b.letters.len())) || !reaches(most(a, b)) { return None; }
    let shared = matched(&a.letters, &b.letters);
    reaches(shared).then_some(2 * shared * 1000 / both)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alike(a: &str, b: &str) -> usize {
        let texts = prepare(&[a, b]);
        likeness(&texts[0], &texts[1], 0).unwrap_or(0)
    }

    /// The longest common subsequence by the table every textbook has.
    fn table(a: &[u16], b: &[u16]) -> usize {
        let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
        for i in 0..a.len() { for j in 0..b.len() { rows[i + 1][j + 1] = if a[i] == b[j] { rows[i][j] + 1 } else { rows[i][j + 1].max(rows[i + 1][j]) }; } }
        rows[a.len()][b.len()]
    }

    #[test]
    fn likeness_is_twice_the_matched_runs_over_both_lengths() {
        assert_eq!(alike("abcd", "abcd"), 1000);
        assert_eq!(alike("abcd", "wxyz"), 0);
        // "bcd" matches; nothing is left on both sides of it at once.
        assert_eq!(alike("abcd", "bcde"), 750);
        // Case is not a difference.
        assert_eq!(alike("A Hearty Stew", "a hearty stew"), 1000);
        // The longest run is taken first even where a different choice would match more:
        // "abc" goes first, which leaves "xy" facing nothing, where the subsequence "xyab"
        // would have been four.
        assert_eq!(alike("xyabc", "abcxy"), 600);
        assert_eq!(alike("A hearty stew popular on Floor 3.", "A hearty stew popular on Floor 4."), 969);
    }

    #[test]
    fn the_most_two_texts_could_match_is_their_longest_common_subsequence() {
        let samples = ["", "a", "abcabcabc", "the quick brown fox jumps over the lazy dog", "Venison and chestnut, thickened with the acorn flour the forest elves grind",
            "A dense dark loaf with a crust that has to be sawn. Every inn sells it by the quarter, and most people in the castle ate little else in their first week.",
            "Four posts, a frame and six boards. It keeps a sleeper off the floor and tells them about every knot in the wood."];
        let texts = prepare(&samples);
        for a in &texts { for b in &texts {
            assert_eq!(most(a, b), table(&a.letters, &b.letters));
            assert!(matched(&a.letters, &b.letters) <= most(a, b));
        } }
    }

    #[test]
    fn a_floor_dismisses_only_what_is_below_it() {
        let texts = prepare(&["abcd", "bcde"]);
        assert_eq!(likeness(&texts[0], &texts[1], 750), Some(750));
        assert_eq!(likeness(&texts[0], &texts[1], 751), None);
    }
}
