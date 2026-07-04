//! Reverse transliteration: hiragana → romaji keystrokes.
//!
//! Used as the fallback for the F9/F10 (full/half-width alphanumeric)
//! transforms when the engine's raw-keystroke record has been invalidated
//! by mid-composition edits. Produces one canonical (Hepburn-style typing)
//! key sequence; it is not guaranteed to match what the user actually
//! typed (e.g. typed "si" comes back as "shi").

use crate::kana::katakana_to_hiragana;

/// Digraphs (拗音) first, then single kana. Ordered longest-match.
const REVERSE_DIGRAPHS: &[(&str, &str)] = &[
    ("きゃ", "kya"),
    ("きゅ", "kyu"),
    ("きょ", "kyo"),
    ("しゃ", "sha"),
    ("しゅ", "shu"),
    ("しょ", "sho"),
    ("ちゃ", "cha"),
    ("ちゅ", "chu"),
    ("ちょ", "cho"),
    ("にゃ", "nya"),
    ("にゅ", "nyu"),
    ("にょ", "nyo"),
    ("ひゃ", "hya"),
    ("ひゅ", "hyu"),
    ("ひょ", "hyo"),
    ("みゃ", "mya"),
    ("みゅ", "myu"),
    ("みょ", "myo"),
    ("りゃ", "rya"),
    ("りゅ", "ryu"),
    ("りょ", "ryo"),
    ("ぎゃ", "gya"),
    ("ぎゅ", "gyu"),
    ("ぎょ", "gyo"),
    ("じゃ", "ja"),
    ("じゅ", "ju"),
    ("じょ", "jo"),
    ("びゃ", "bya"),
    ("びゅ", "byu"),
    ("びょ", "byo"),
    ("ぴゃ", "pya"),
    ("ぴゅ", "pyu"),
    ("ぴょ", "pyo"),
    ("ぢゃ", "dya"),
    ("ぢゅ", "dyu"),
    ("ぢょ", "dyo"),
    ("ふぁ", "fa"),
    ("ふぃ", "fi"),
    ("ふぇ", "fe"),
    ("ふぉ", "fo"),
    ("うぃ", "wi"),
    ("うぇ", "we"),
    ("うぉ", "who"),
    ("てぃ", "thi"),
    ("でぃ", "dhi"),
    ("でゅ", "dhu"),
    ("ヴぁ", "va"),
    ("ヴぃ", "vi"),
    ("ヴぇ", "ve"),
    ("ヴぉ", "vo"),
];

const REVERSE_SINGLES: &[(&str, &str)] = &[
    ("あ", "a"),
    ("い", "i"),
    ("う", "u"),
    ("え", "e"),
    ("お", "o"),
    ("か", "ka"),
    ("き", "ki"),
    ("く", "ku"),
    ("け", "ke"),
    ("こ", "ko"),
    ("さ", "sa"),
    ("し", "shi"),
    ("す", "su"),
    ("せ", "se"),
    ("そ", "so"),
    ("た", "ta"),
    ("ち", "chi"),
    ("つ", "tsu"),
    ("て", "te"),
    ("と", "to"),
    ("な", "na"),
    ("に", "ni"),
    ("ぬ", "nu"),
    ("ね", "ne"),
    ("の", "no"),
    ("は", "ha"),
    ("ひ", "hi"),
    ("ふ", "fu"),
    ("へ", "he"),
    ("ほ", "ho"),
    ("ま", "ma"),
    ("み", "mi"),
    ("む", "mu"),
    ("め", "me"),
    ("も", "mo"),
    ("や", "ya"),
    ("ゆ", "yu"),
    ("よ", "yo"),
    ("ら", "ra"),
    ("り", "ri"),
    ("る", "ru"),
    ("れ", "re"),
    ("ろ", "ro"),
    ("わ", "wa"),
    ("を", "wo"),
    ("ん", "nn"),
    ("が", "ga"),
    ("ぎ", "gi"),
    ("ぐ", "gu"),
    ("げ", "ge"),
    ("ご", "go"),
    ("ざ", "za"),
    ("じ", "ji"),
    ("ず", "zu"),
    ("ぜ", "ze"),
    ("ぞ", "zo"),
    ("だ", "da"),
    ("ぢ", "di"),
    ("づ", "du"),
    ("で", "de"),
    ("ど", "do"),
    ("ば", "ba"),
    ("び", "bi"),
    ("ぶ", "bu"),
    ("べ", "be"),
    ("ぼ", "bo"),
    ("ぱ", "pa"),
    ("ぴ", "pi"),
    ("ぷ", "pu"),
    ("ぺ", "pe"),
    ("ぽ", "po"),
    ("ぁ", "xa"),
    ("ぃ", "xi"),
    ("ぅ", "xu"),
    ("ぇ", "xe"),
    ("ぉ", "xo"),
    ("ゃ", "xya"),
    ("ゅ", "xyu"),
    ("ょ", "xyo"),
    ("ゎ", "xwa"),
    ("ヴ", "vu"),
    ("ー", "-"),
];

fn lookup(rest: &str) -> Option<(&'static str, &'static str)> {
    REVERSE_DIGRAPHS
        .iter()
        .chain(REVERSE_SINGLES.iter())
        .find(|(kana, _)| rest.starts_with(kana))
        .copied()
}

/// Transliterate hiragana (and katakana, folded to hiragana) back into one
/// canonical romaji key sequence. Characters with no mapping (ASCII,
/// punctuation, kanji) pass through unchanged. っ doubles the following
/// consonant (がっこう → gakkou); a trailing/isolated っ becomes "xtu".
pub fn hiragana_to_romaji(text: &str) -> String {
    let text = katakana_to_hiragana(text);
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();

    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('っ') {
            match lookup(stripped) {
                // Double the consonant of the next kana (っ + か → kka).
                Some((_, romaji)) if romaji.starts_with(|c: char| c.is_ascii_consonant()) => {
                    out.push(romaji.chars().next().unwrap());
                }
                _ => out.push_str("xtu"),
            }
            rest = stripped;
            continue;
        }
        match lookup(rest) {
            Some((kana, romaji)) => {
                out.push_str(romaji);
                rest = &rest[kana.len()..];
            }
            None => {
                let ch = rest.chars().next().unwrap();
                out.push(ch);
                rest = &rest[ch.len_utf8()..];
            }
        }
    }
    out
}

trait AsciiConsonant {
    fn is_ascii_consonant(&self) -> bool;
}

impl AsciiConsonant for char {
    fn is_ascii_consonant(&self) -> bool {
        self.is_ascii_alphabetic() && !matches!(self, 'a' | 'i' | 'u' | 'e' | 'o')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_words() {
        assert_eq!(hiragana_to_romaji("にほん"), "nihonn");
        assert_eq!(hiragana_to_romaji("すし"), "sushi");
        assert_eq!(hiragana_to_romaji("きゃく"), "kyaku");
    }

    #[test]
    fn test_sokuon_doubles_consonant() {
        assert_eq!(hiragana_to_romaji("がっこう"), "gakkou");
        assert_eq!(hiragana_to_romaji("ざっし"), "zasshi");
    }

    #[test]
    fn test_trailing_sokuon() {
        assert_eq!(hiragana_to_romaji("あっ"), "axtu");
    }

    #[test]
    fn test_katakana_folded() {
        assert_eq!(hiragana_to_romaji("スーパー"), "su-pa-");
    }

    #[test]
    fn test_non_kana_passthrough() {
        assert_eq!(hiragana_to_romaji("あabc漢"), "aabc漢");
    }
}
