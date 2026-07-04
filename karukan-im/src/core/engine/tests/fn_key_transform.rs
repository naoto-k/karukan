use super::*;

// --- F6/F7/F8 one-shot composition transforms (macOS-standard behavior) ---
//
// F6 = hiragana, F7 = katakana, F8 = half-width katakana. Each transforms
// only the current composition; commit clears the transform and the next
// input starts as normal hiragana.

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

#[test]
fn test_f7_converts_composing_to_katakana() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");

    let result = engine.process_key(&press_key(Keysym::F7));
    assert!(result.consumed);
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");
}

#[test]
fn test_f7_commit_is_katakana_and_next_input_is_hiragana() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::F7));

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("ニホン"));

    // One-shot: the next composition is normal hiragana again.
    type_str(&mut engine, "ka");
    assert_eq!(engine.preedit().unwrap().text(), "か");
}

#[test]
fn test_f8_converts_composing_to_half_katakana() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "gakkou");

    engine.process_key(&press_key(Keysym::F8));
    assert_eq!(engine.preedit().unwrap().text(), "ｶﾞｯｺｳ");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("ｶﾞｯｺｳ"));
}

#[test]
fn test_f6_reverts_to_hiragana_after_f7() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");

    engine.process_key(&press_key(Keysym::F7));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");

    engine.process_key(&press_key(Keysym::F6));
    assert_eq!(engine.preedit().unwrap().text(), "にほん");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("にほん"));
}

#[test]
fn test_transforms_switch_between_each_other() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");

    engine.process_key(&press_key(Keysym::F8));
    assert_eq!(engine.preedit().unwrap().text(), "ﾆﾎﾝ");

    engine.process_key(&press_key(Keysym::F7));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");
}

#[test]
fn test_typing_after_f7_clears_transform() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::F7));

    // Editing resumes normal hiragana composition (one-shot transform).
    type_str(&mut engine, "ga");
    assert_eq!(engine.preedit().unwrap().text(), "にほんが");
}

#[test]
fn test_backspace_after_f7_clears_transform() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::F7));

    engine.process_key(&press_key(Keysym::BACKSPACE));
    assert_eq!(engine.preedit().unwrap().text(), "にほ");
}

#[test]
fn test_escape_after_f7_reverts_then_cancels() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::F7));

    // First Escape: back to the hiragana reading, still composing.
    engine.process_key(&press_key(Keysym::ESCAPE));
    assert_eq!(engine.preedit().unwrap().text(), "にほん");

    // Second Escape: cancel the composition entirely.
    engine.process_key(&press_key(Keysym::ESCAPE));
    assert!(engine.preedit().is_none() || engine.preedit().unwrap().text().is_empty());
}

#[test]
fn test_fn_keys_pass_through_when_empty() {
    let mut engine = InputMethodEngine::new();
    for keysym in [Keysym::F6, Keysym::F7, Keysym::F8] {
        let result = engine.process_key(&press_key(keysym));
        assert!(
            !result.consumed,
            "{:?} should pass through in Empty",
            keysym
        );
    }
}

#[test]
fn test_f7_from_conversion_state_transforms_reading() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");

    // Enter conversion mode (fallback candidates; no model needed).
    engine.process_key(&press_key(Keysym::SPACE));
    assert!(matches!(engine.state, InputState::Conversion { .. }));

    // F7 drops the candidate list and shows the katakana reading.
    let result = engine.process_key(&press_key(Keysym::F7));
    assert!(result.consumed);
    assert!(matches!(engine.state, InputState::Composing { .. }));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("ニホン"));
}

#[test]
fn test_f6_in_katakana_mode_shows_hiragana() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");

    // Ctrl+K: persistent katakana mode shows ニホン.
    engine.process_key(&press_ctrl(Keysym::KEY_K));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");

    // F6 transform wins over the katakana mode display.
    engine.process_key(&press_key(Keysym::F6));
    assert_eq!(engine.preedit().unwrap().text(), "にほん");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("にほん"));
}

#[test]
fn test_f7_with_live_conversion_overrides_live_text() {
    let mut engine = make_live_conversion_engine();
    type_str(&mut engine, "nihonn");

    // Live conversion may be showing converted text; F7 must show the
    // katakana reading instead.
    engine.process_key(&press_key(Keysym::F7));
    assert_eq!(engine.preedit().unwrap().text(), "ニホン");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("ニホン"));
}
