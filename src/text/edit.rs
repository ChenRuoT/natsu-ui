//! Offsets and boundaries in plain text. Everything here is a byte offset on a
//! character boundary unless its name says otherwise.
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub fn clip(text: &str, mut at: usize) -> usize {
    at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}
pub fn clip_range(text: &str, r: Range<usize>) -> Range<usize> {
    let (a, b) = (clip(text, r.start), clip(text, r.end));
    a.min(b)..a.max(b)
}
pub fn previous(text: &str, at: usize) -> usize {
    text[..at]
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(i, _)| i)
}
pub fn next(text: &str, at: usize) -> usize {
    text[at..]
        .graphemes(true)
        .next()
        .map_or(text.len(), |g| at + g.len())
}
pub fn previous_word(text: &str, at: usize) -> usize {
    text[..at]
        .unicode_word_indices()
        .next_back()
        .map_or(0, |(i, _)| i)
}
pub fn next_word(text: &str, at: usize) -> usize {
    text[at..]
        .unicode_word_indices()
        .next()
        .map_or(text.len(), |(i, w)| at + i + w.len())
}
/// The word, or the run between words, around a double click.
pub fn word_at(text: &str, at: usize) -> Range<usize> {
    text.split_word_bound_indices()
        .map(|(i, w)| i..i + w.len())
        .find(|r| r.contains(&at))
        .unwrap_or_else(|| previous_word(text, at)..text.len())
}
pub fn line_at(text: &str, at: usize) -> Range<usize> {
    let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let end = text[at..].find('\n').map_or(text.len(), |i| at + i);
    start..end
}
pub fn to_utf16(text: &str, at: usize) -> usize {
    text[..clip(text, at)].encode_utf16().count()
}
pub fn from_utf16(text: &str, units: usize) -> usize {
    let mut seen = 0;
    for (i, c) in text.char_indices() {
        if seen >= units {
            return i;
        }
        seen += c.len_utf16();
    }
    text.len()
}
/// What may be inserted: one line where asked, no stray control characters,
/// and no more than the remaining `room` in visible characters.
pub fn admit(text: &str, multiline: bool, room: Option<usize>) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = if multiline {
        text
    } else {
        text.trim_matches('\n').replace('\n', " ")
    };
    let clean = text
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect::<String>();
    match room {
        Some(room) => clean.graphemes(true).take(room).collect(),
        None => clean,
    }
}
pub fn count(text: &str) -> usize {
    text.graphemes(true).count()
}

pub const BULLET: &str = "•";
/// Secret text is drawn as one bullet per visible character.
pub fn veil(text: &str) -> String {
    BULLET.repeat(count(text))
}
pub fn to_veil(text: &str, at: usize) -> usize {
    count(&text[..clip(text, at)]) * BULLET.len()
}
pub fn from_veil(text: &str, at: usize) -> usize {
    text.grapheme_indices(true)
        .nth(at / BULLET.len())
        .map_or(text.len(), |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries_follow_visible_characters() {
        let text = "夏e\u{301}👩‍🚀z";
        let stops: Vec<_> =
            std::iter::successors(Some(0), |at| (*at < text.len()).then(|| next(text, *at)))
                .collect();
        assert_eq!(stops, [0, 3, 6, 17, 18]);
        assert_eq!(previous(text, 17), 6);
        assert_eq!(clip(text, 2), 0);
        assert_eq!(from_utf16(text, to_utf16(text, 6)), 6);
        assert_eq!(from_utf16(text, 999), text.len());
        assert_eq!(from_veil(text, to_veil(text, 6)), 6);
        assert_eq!(veil(text).len(), 4 * BULLET.len());
    }
    #[test]
    fn words_and_lines() {
        let text = "move the glass\n第二行";
        assert_eq!(previous_word(text, 7), 5);
        assert_eq!(next_word(text, 4), 8);
        assert_eq!(&text[word_at(text, 10)], "glass");
        assert_eq!(&text[line_at(text, 18)], "第二行");
        assert_eq!(word_at("ab", 2), 0..2);
    }
    #[test]
    fn a_single_line_takes_no_breaks() {
        assert_eq!(admit("a\r\nb\n", false, None), "a b");
        assert_eq!(admit("\r", false, None), "");
        assert_eq!(admit("a\rb\u{7}", true, None), "a\nb");
        assert_eq!(admit("冰川蓝", false, Some(2)), "冰川");
    }
}
