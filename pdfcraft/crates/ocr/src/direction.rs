//! Where the characters of a word read right to left sit on the page.
//!
//! An engine reports a word's text in reading order. A page shows Hebrew and Arabic letters from the right, while
//! digits and Latin letters inside them still run from the left. A text layer puts each character where its ink is,
//! as any PDF does, so that a reader which works out the reading order from the positions (ours, and other
//! viewers') gets the word back as it was read.

use unicode_bidi::{BidiClass, Level, ParagraphBidiInfo, bidi_class};

/// Whether `text` holds a letter that is read right to left (Hebrew, Arabic and the other such scripts).
pub fn reads_right_to_left(text: &str) -> bool {
    text.chars().any(|c| matches!(bidi_class(c), BidiClass::R | BidiClass::AL))
}

/// The characters of `word`, given in reading order, in the order they sit on the page from left to right.
///
/// A word without right-to-left letters is returned as it is. Otherwise the Unicode bidirectional algorithm orders it
/// as part of right-to-left text: its letters run from the right, a number or a Latin word inside it keeps running
/// from the left, and punctuation at its end comes out on the left.
pub fn visual_chars(word: &str) -> Vec<char> {
    if !reads_right_to_left(word) {
        return word.chars().collect();
    }
    let bidi = ParagraphBidiInfo::new(word, Some(Level::rtl()));
    let (levels, runs) = bidi.visual_runs(0..word.len());
    let mut out = Vec::with_capacity(word.len());
    for run in runs {
        let Some(part) = word.get(run.clone()) else { continue };
        if levels.get(run.start).is_some_and(Level::is_rtl) {
            out.extend(part.chars().rev());
        } else {
            out.extend(part.chars());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(word: &str) -> String {
        visual_chars(word).into_iter().collect()
    }

    /// A Hebrew word sits on the page from the right; reversing what is drawn gives the reading order back.
    #[test]
    fn a_hebrew_word_is_drawn_from_the_right() {
        let drawn = shown("שלום");
        assert_eq!(drawn.chars().rev().collect::<String>(), "שלום");
        assert_ne!(drawn, "שלום");
    }

    /// Latin words and numbers are not touched, whatever surrounds them on the line.
    #[test]
    fn words_without_right_to_left_letters_stay_as_read() {
        for word in ["PDF", "2026,", "9:00", "library@example.org", ""] {
            assert_eq!(shown(word), word);
            assert!(!reads_right_to_left(word));
        }
    }

    /// A number inside a Hebrew word still runs from the left, and trailing punctuation lands on the left end.
    #[test]
    fn numbers_keep_their_direction_and_trailing_punctuation_moves_left() {
        let drawn = shown("ל-17:00");
        assert!(drawn.contains("17:00"), "{drawn}");
        assert!(drawn.ends_with('ל'), "the letter read first is the rightmost: {drawn}");
        let drawn = shown("קוראים,");
        assert!(drawn.starts_with(','), "{drawn}");
    }

    /// Every character is kept exactly once, vowel points included.
    #[test]
    fn nothing_is_lost_or_added() {
        for word in ["הַיֶּלֶד", "א׳–ה׳", "(שלום)", "ב-PDF"] {
            let mut read: Vec<char> = word.chars().collect();
            let mut drawn = visual_chars(word);
            read.sort_unstable();
            drawn.sort_unstable();
            assert_eq!(read, drawn, "{word}");
        }
    }
}
