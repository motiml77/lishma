//! Hebrew after recognition: the second pass that reads Hebrew and English together, and the tidying of recognised
//! words (geresh and gershayim, vowel points).

/// The language Hebrew's second pass reads in ([`second_pass`]): Hebrew and English together. The Hebrew model reads
/// Latin words, numbers and addresses inside Hebrew text poorly; the combined model reads them well and Hebrew a little
/// less well, so both readings are merged word by word.
pub const SECOND_PASS: &str = "he+en";

/// The language a second pass reads in for a page in `language`, when one is worth running.
pub fn second_pass(language: &str) -> Option<&'static str> {
    (language.trim().eq_ignore_ascii_case("he")).then_some(SECOND_PASS)
}

use std::sync::Arc;

use crate::merge::{ROVER_MAX_COMPARISONS, iou};
use crate::{Line, OcrError, OcrImage, RecognizeOptions, Recognizer, Word, reads_right_to_left};

/// How sure a reading in another script must be to replace a word ([`merge_passes`]).
pub const OTHER_SCRIPT_SURE: f32 = 85.0;
/// Below this confidence a word may be replaced by a sure reading in another script.
pub const OTHER_SCRIPT_UNSURE: f32 = 50.0;

/// Whether the second pass's `claim` replaces the first pass's `word`, which it overlaps. In the same script the more
/// confident reading wins. A reading in another script (Latin letters or digits where the word has Hebrew letters)
/// wins only when it is sure ([`OTHER_SCRIPT_SURE`]) and the word is not ([`OTHER_SCRIPT_UNSURE`]): the combined
/// model is confident about Latin shapes it finds in pointed Hebrew, and its confidence alone would replace good
/// Hebrew words with Latin letters.
fn replaces(claim: &Word, word: &Word) -> bool {
    let (Some(c), Some(w)) = (claim.confidence, word.confidence) else { return false };
    if reads_right_to_left(&claim.text) == reads_right_to_left(&word.text) {
        return c > w;
    }
    c >= OTHER_SCRIPT_SURE && w < OTHER_SCRIPT_UNSURE
}

/// Whether the boxes `a` and `b` share at least a third of the smaller one's area: the same ink, however each pass
/// cut it into words.
fn same_ink(a: &[f32; 4], b: &[f32; 4]) -> bool {
    let w = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
    let h = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let area = |r: &[f32; 4]| (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0);
    let smaller = area(a).min(area(b));
    smaller > 0.0 && w * h * 3.0 >= smaller
}

/// The two passes' readings of one page merged word by word. The first pass's lines and words stand; a word takes
/// the second pass's reading of the same box (IoU 0.5 or more) when [`replaces`] says so. A second-pass word over no
/// first-pass ink is a word the first pass missed and is added; one over first-pass ink is the same ink cut another
/// way and is dropped, so nothing is written twice. Over [`ROVER_MAX_COMPARISONS`] the first pass stands alone.
pub fn merge_passes(first: Vec<Line>, second: Vec<Line>) -> Vec<Line> {
    let (a, b) = (first.iter().map(|l| l.words.len()).sum::<usize>(), second.iter().map(|l| l.words.len()).sum::<usize>());
    if a.saturating_mul(b) > ROVER_MAX_COMPARISONS {
        return first;
    }
    let mut unused: Vec<Vec<Option<Word>>> = second.into_iter().map(|l| l.words.into_iter().map(Some).collect()).collect();
    let mut merged = first;
    for word in merged.iter_mut().flat_map(|l| l.words.iter_mut()) {
        let mut best: Option<(f64, usize, usize)> = None;
        for (li, words) in unused.iter().enumerate() {
            for (wi, slot) in words.iter().enumerate() {
                let Some(w) = slot else { continue };
                let score = iou(&word.rect, &w.rect);
                if score >= 0.5 && best.is_none_or(|(b, _, _)| score > b) {
                    best = Some((score, li, wi));
                }
            }
        }
        let Some((_, li, wi)) = best else { continue };
        if let Some(claim) = unused.get_mut(li).and_then(|l| l.get_mut(wi)).and_then(Option::take)
            && replaces(&claim, word)
        {
            *word = Word { source: word.source.clone(), ..claim };
        }
    }
    let read: Vec<[f32; 4]> = merged.iter().flat_map(|l| l.words.iter().map(|w| w.rect)).collect();
    for line in unused {
        let words: Vec<Word> = line.into_iter().flatten().filter(|w| !read.iter().any(|r| same_ink(r, &w.rect))).collect();
        if !words.is_empty() {
            merged.push(Line { words });
        }
    }
    merged
}

/// An engine reading Hebrew in two passes: the page's own language, then [`SECOND_PASS`], merged by [`merge_passes`],
/// and every word tidied ([`tidy`]). When the second pass fails, the first pass's reading stands.
pub struct TwoPass {
    inner: Arc<dyn Recognizer>,
    second: &'static str,
    keep_points: bool,
}

impl TwoPass {
    /// `inner` reading in two passes, the second in `second`; vowel points kept when `keep_points`.
    pub fn new(inner: Arc<dyn Recognizer>, second: &'static str, keep_points: bool) -> TwoPass {
        TwoPass { inner, second, keep_points }
    }
}

impl Recognizer for TwoPass {
    fn id(&self) -> &'static str {
        self.inner.id()
    }

    fn available(&self) -> bool {
        self.inner.available()
    }

    fn languages(&self) -> Vec<(String, String)> {
        self.inner.languages()
    }

    fn recognize(&self, image: &OcrImage, options: &RecognizeOptions) -> Result<Vec<Line>, OcrError> {
        let first = self.inner.recognize(image, options)?;
        let lines = match self.inner.recognize(image, &RecognizeOptions { language: self.second.into() }) {
            Ok(second) => merge_passes(first, second),
            Err(_) => first,
        };
        Ok(lines
            .into_iter()
            .map(|mut line| {
                for word in &mut line.words {
                    word.text = tidy(&word.text, self.keep_points);
                }
                line.words.retain(|w| !w.text.trim().is_empty());
                line
            })
            .filter(|line| !line.words.is_empty())
            .collect())
    }
}

/// Whether `c` is a Hebrew vowel point or cantillation mark (not the maqaf, paseq, sof pasuq or nun hafukha, which are
/// punctuation).
pub fn is_point(c: char) -> bool {
    matches!(c, '\u{0591}'..='\u{05BD}' | '\u{05BF}' | '\u{05C1}' | '\u{05C2}' | '\u{05C4}' | '\u{05C5}' | '\u{05C7}')
}

fn is_letter(c: char) -> bool {
    matches!(c, '\u{05D0}'..='\u{05EA}')
}

/// A recognised Hebrew word as it is written. A word without Hebrew letters is returned as it is.
///
/// - Gershayim: the engines read ״ as `"` or as an apostrophe followed by yod (`'י`), so an acronym such as דוא״ל comes
///   back as דוא"ל or דוא'יל. Either one between letters, with exactly one letter after it, becomes ״.
/// - Geresh: an apostrophe right after a Hebrew letter (א', ג'ירפה) becomes ׳.
/// - Vowel points and cantillation marks are dropped unless `keep_points`: the engines read them only in part, and a
///   search, typed without points, finds a word without them.
pub fn tidy(word: &str, keep_points: bool) -> String {
    if !word.chars().any(is_letter) {
        return word.to_owned();
    }
    let chars: Vec<char> = word.chars().filter(|&c| keep_points || !is_point(c)).collect();
    // The letters (and points) after position `i` up to the end of the word or its trailing punctuation.
    let letters_after = |i: usize| chars.iter().skip(i).take_while(|&&c| is_letter(c) || is_point(c)).filter(|&&c| is_letter(c)).count();
    let quote = |c: char| matches!(c, '\'' | '’' | '`' | '´');
    let mut out = String::with_capacity(word.len());
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let after_letter = i > 0 && chars.get(i - 1).is_some_and(|&p| is_letter(p) || is_point(p));
        if after_letter && (c == '"' || c == '״') && letters_after(i + 1) == 1 {
            out.push('״');
            i += 1;
        } else if after_letter && quote(c) && chars.get(i + 1) == Some(&'י') && letters_after(i + 2) == 1 {
            out.push('״');
            i += 2;
        } else if after_letter && quote(c) {
            out.push('׳');
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acronyms_get_their_gershayim() {
        for read in ["דוא\"ל", "דוא'יל", "דוא״ל", "דוא'יל,"] {
            assert!(tidy(read, false).starts_with("דוא״ל"), "{read} → {}", tidy(read, false));
        }
    }

    #[test]
    fn an_apostrophe_after_a_letter_is_a_geresh() {
        assert_eq!(tidy("לאינץ',", false), "לאינץ׳,");
        assert_eq!(tidy("ג'ירפה", false), "ג׳ירפה", "a yod followed by more letters is part of the word");
        assert_eq!(tidy("ה'", false), "ה׳");
    }

    #[test]
    fn points_go_unless_kept_and_other_words_are_untouched() {
        assert_eq!(tidy("הַיֶּלֶד", false), "הילד");
        assert_eq!(tidy("הַיֶּלֶד", true), "הַיֶּלֶד");
        assert_eq!(tidy("בֵּית־סֵפֶר", false), "בית־ספר", "the maqaf stays");
        for word in ["PDF", "don't", "12,480", "\"quoted\""] {
            assert_eq!(tidy(word, false), word);
        }
    }

    #[test]
    fn only_hebrew_has_a_second_pass() {
        assert_eq!(second_pass("he"), Some(SECOND_PASS));
        assert_eq!(second_pass("en"), None);
    }

    /// A confident Latin reading replaces an unsure Hebrew one ("PDF" read as "תפס") but not a fairly sure Hebrew word
    /// or one the combined model is unsure of; a second-pass word over first-pass ink is not added twice, and one over
    /// fresh ink is.
    #[test]
    fn the_passes_merge_by_script_and_write_nothing_twice() {
        let at = |x: f32| [x, 0.0, x + 40.0, 12.0];
        let word = |text: &str, x: f32, conf: f32| Word::new(text, at(x), "tesseract").with_confidence(conf);
        let first =
            vec![Line { words: vec![word("תפס", 0.0, 27.0), word("עם", 100.0, 82.0), word("קצר", 200.0, 27.0), word("10", 300.0, 65.0)] }];
        let second = vec![Line {
            words: vec![
                word("PDF", 0.0, 90.0),
                word("DU", 100.0, 90.5),
                word("TER", 200.0, 45.0),
                word("12,480", 300.0, 96.0),
                Word::new("D", [125.0, 0.0, 150.0, 12.0], "tesseract").with_confidence(95.0),
                word("library@example.org", 500.0, 90.0),
            ],
        }];
        let texts: Vec<String> = merge_passes(first, second).into_iter().flat_map(|l| l.words).map(|w| w.text).collect();
        assert_eq!(texts, ["PDF", "עם", "קצר", "12,480", "library@example.org"]);
    }
}
