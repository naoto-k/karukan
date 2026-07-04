use super::*;

// --- Standard-IME alignment behaviors ---
//
// (a) Trailing "n" resolves to ん on flush (commit / convert / F-key).
// (b) The Shift+letter alphabet mode is scoped to one composition by
//     default (`shift_alphabet_persist = false`); commit/cancel reverts
//     to hiragana like the macOS Japanese IM and Mozc.

fn committed_text(result: &EngineResult) -> Option<String> {
    result.actions.iter().find_map(|a| match a {
        EngineAction::Commit(t) => Some(t.clone()),
        _ => None,
    })
}

fn type_str(engine: &mut InputMethodEngine, s: &str) {
    for ch in s.chars() {
        engine.process_key(&press(ch));
    }
}

// --- (a) trailing n ---

#[test]
fn test_commit_resolves_trailing_n() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("にほん"));
}

#[test]
fn test_f7_resolves_trailing_n() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");

    engine.process_key(&press_key(Keysym::F7));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");
}

// --- (b) alphabet mode scoped to one composition ---

#[test]
fn test_alphabet_mode_ends_on_commit_by_default() {
    let mut engine = InputMethodEngine::new();

    // Shift+A enters alphabet mode and types "A".
    engine.process_key(&press_shift('A'));
    assert!(engine.input_mode == InputMode::Alphabet);
    type_str(&mut engine, "pple");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("Apple"));

    // Standard behavior: the next input is hiragana again.
    assert!(engine.input_mode == InputMode::Hiragana);
    type_str(&mut engine, "ka");
    assert_eq!(engine.preedit().unwrap().text(), "か");
}

#[test]
fn test_alphabet_mode_ends_on_cancel_by_default() {
    let mut engine = InputMethodEngine::new();

    engine.process_key(&press_shift('A'));
    assert!(engine.input_mode == InputMode::Alphabet);

    engine.process_key(&press_key(Keysym::ESCAPE));
    assert!(engine.input_mode == InputMode::Hiragana);
}

#[test]
fn test_alphabet_mode_ends_on_erase_to_empty_by_default() {
    let mut engine = InputMethodEngine::new();

    engine.process_key(&press_shift('A'));
    assert!(engine.input_mode == InputMode::Alphabet);

    engine.process_key(&press_key(Keysym::BACKSPACE));
    assert!(engine.input_mode == InputMode::Hiragana);
}

// --- (c) F9/F10 ASCII transforms of the raw keystrokes ---

#[test]
fn test_f10_shows_raw_keystrokes() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");

    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "nihon");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("nihon"));
}

#[test]
fn test_f10_cycles_case() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");

    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "nihon");
    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "NIHON");
    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "Nihon");
    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "nihon");
}

#[test]
fn test_f9_shows_fullwidth_ascii() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");

    engine.process_key(&press_key(Keysym::F9));
    assert_eq!(engine.preedit().unwrap().text(), "ｎｉｈｏｎ");

    engine.process_key(&press_key(Keysym::F9));
    assert_eq!(engine.preedit().unwrap().text(), "ＮＩＨＯＮ");
}

#[test]
fn test_f10_then_f7_switches_to_katakana() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");

    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "nihon");

    engine.process_key(&press_key(Keysym::F7));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");

    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "nihon");
}

#[test]
fn test_f10_falls_back_to_reverse_transliteration_after_edit() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "sushi");
    assert_eq!(engine.preedit().unwrap().text(), "すし");

    // Backspace on composed text invalidates the raw record.
    engine.process_key(&press_key(Keysym::BACKSPACE));
    assert_eq!(engine.preedit().unwrap().text(), "す");

    engine.process_key(&press_key(Keysym::F10));
    assert_eq!(engine.preedit().unwrap().text(), "su");
}

#[test]
fn test_f10_from_conversion_state() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");
    engine.process_key(&press_key(Keysym::SPACE));
    assert!(matches!(engine.state, InputState::Conversion { .. }));

    engine.process_key(&press_key(Keysym::F10));
    assert!(matches!(engine.state, InputState::Composing { .. }));
    assert_eq!(engine.preedit().unwrap().text(), "nihon");
}

#[test]
fn test_typing_after_f10_resumes_hiragana() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihon");
    engine.process_key(&press_key(Keysym::F10));

    type_str(&mut engine, "ga");
    assert_eq!(engine.preedit().unwrap().text(), "にほんが");
}

#[test]
fn test_alphabet_mode_persists_with_config() {
    let mut engine = InputMethodEngine::new();
    engine.config.shift_alphabet_persist = true;

    engine.process_key(&press_shift('A'));
    engine.process_key(&press_key(Keysym::RETURN));

    // Legacy behavior: mode persists until 右⌘/かな.
    assert!(engine.input_mode == InputMode::Alphabet);
    let result = engine.process_key(&press_key(Keysym::SUPER_R));
    assert!(result.consumed);
    assert!(engine.input_mode == InputMode::Hiragana);
}
