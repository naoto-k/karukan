use super::*;

// --- Phase 1: conversion-range resize with Shift+←/→ ---
//
// Shift+← shrinks the converted head of the reading by one char; the
// remaining tail stays as raw kana appended to the preedit and the commit.
// Shift+→ grows the head back. Model-free environments still produce
// deterministic fallback candidates (reading + katakana), which these
// tests rely on.

fn press_shift_key(keysym: Keysym) -> KeyEvent {
    KeyEvent::new(keysym, KeyModifiers::new().with_shift(true), true)
}

fn committed_text(result: &EngineResult) -> Option<String> {
    result.actions.iter().find_map(|a| match a {
        EngineAction::Commit(t) => Some(t.clone()),
        _ => None,
    })
}

fn shown_candidates(result: &EngineResult) -> Option<Vec<String>> {
    result.actions.iter().find_map(|a| match a {
        EngineAction::ShowCandidates(list) => {
            Some(list.candidates().iter().map(|c| c.text.clone()).collect())
        }
        _ => None,
    })
}

fn type_str(engine: &mut InputMethodEngine, s: &str) {
    for ch in s.chars() {
        engine.process_key(&press(ch));
    }
}

#[test]
fn test_shift_left_shrinks_conversion_head() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    assert!(matches!(engine.state, InputState::Conversion { .. }));

    let result = engine.process_key(&press_shift_key(Keysym::LEFT));
    assert!(result.consumed);
    assert!(matches!(engine.state, InputState::Conversion { .. }));

    // Candidates are rebuilt for the head "にほ" (katakana fallback ニホ).
    let candidates = shown_candidates(&result).expect("candidates should be reshown");
    assert!(
        candidates.iter().any(|c| c == "ニホ"),
        "candidates should be for the head にほ, got {:?}",
        candidates
    );
    // The tail ん is appended to the preedit.
    assert_eq!(engine.preedit().unwrap().text(), "にほん");
}

#[test]
fn test_shift_right_grows_conversion_head_back() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));

    engine.process_key(&press_shift_key(Keysym::LEFT));
    let result = engine.process_key(&press_shift_key(Keysym::RIGHT));

    // Back to the full reading にほん (katakana fallback ニホン).
    let candidates = shown_candidates(&result).expect("candidates should be reshown");
    assert!(
        candidates.iter().any(|c| c == "ニホン"),
        "candidates should be for the full reading, got {:?}",
        candidates
    );
}

#[test]
fn test_shrink_stops_at_one_char() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "ai"); // あい
    engine.process_key(&press_key(Keysym::SPACE));

    engine.process_key(&press_shift_key(Keysym::LEFT));
    let result = engine.process_key(&press_shift_key(Keysym::LEFT));
    assert!(result.consumed);

    // Head stays at 1 char: preedit is still あ + tail い.
    assert_eq!(engine.preedit().unwrap().text(), "あい");
}

#[test]
fn test_commit_appends_tail() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));

    // Navigate to the katakana candidate of the head (ニホ), then commit:
    // the raw tail ん must be appended.
    let mut selected = String::new();
    for _ in 0..10 {
        let result = engine.process_key(&press_key(Keysym::SPACE));
        if let Some(cands) = shown_candidates(&result)
            && let InputState::Conversion { candidates, .. } = &engine.state
        {
            let _ = cands;
            selected = candidates.selected_text().unwrap_or("").to_string();
            if selected == "ニホ" {
                break;
            }
        }
    }
    assert_eq!(selected, "ニホ", "should reach the katakana head candidate");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("ニホん"));
}

#[test]
fn test_digit_select_appends_tail() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));

    // Candidate 1 is the hiragana fallback for the head にほ; digit-commit
    // must append the tail ん.
    let result = engine.process_key(&press('1'));
    assert_eq!(committed_text(&result).as_deref(), Some("にほん"));
}

// --- Focus movement between the converted head and the raw tail ---

#[test]
fn test_plain_arrows_are_consumed_without_tail() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "ai");
    engine.process_key(&press_key(Keysym::SPACE));
    let before = engine.preedit().unwrap().text().to_string();

    // No tail: arrows are consumed no-ops (never leaked to the app).
    let result = engine.process_key(&press_key(Keysym::RIGHT));
    assert!(result.consumed);
    assert!(matches!(engine.state, InputState::Conversion { .. }));
    assert_eq!(engine.preedit().unwrap().text(), before);

    let result = engine.process_key(&press_key(Keysym::LEFT));
    assert!(result.consumed);
    assert_eq!(engine.preedit().unwrap().text(), before);
}

#[test]
fn test_right_moves_focus_to_tail() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT)); // head にほ / tail ん

    let result = engine.process_key(&press_key(Keysym::RIGHT));
    assert!(result.consumed);

    // Candidates are now for the tail ん (katakana fallback ン).
    let candidates = shown_candidates(&result).expect("tail candidates should be shown");
    assert!(
        candidates.iter().any(|c| c == "ン"),
        "candidates should be for the tail ん, got {:?}",
        candidates
    );
    // Preedit: frozen head choice にほ + selected tail candidate ん.
    assert_eq!(engine.preedit().unwrap().text(), "にほん");
}

#[test]
fn test_tail_candidate_selection_commits_both_parts() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));
    engine.process_key(&press_key(Keysym::RIGHT));

    // Pick the katakana tail candidate ン.
    let mut selected = String::new();
    for _ in 0..10 {
        engine.process_key(&press_key(Keysym::SPACE));
        if let InputState::Conversion { candidates, .. } = &engine.state {
            selected = candidates.selected_text().unwrap_or("").to_string();
            if selected == "ン" {
                break;
            }
        }
    }
    assert_eq!(selected, "ン", "should reach the katakana tail candidate");

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("にほン"));
}

#[test]
fn test_left_returns_focus_to_head_preserving_choice() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));

    // Choose the katakana head candidate ニホ.
    let mut selected = String::new();
    for _ in 0..10 {
        engine.process_key(&press_key(Keysym::SPACE));
        if let InputState::Conversion { candidates, .. } = &engine.state {
            selected = candidates.selected_text().unwrap_or("").to_string();
            if selected == "ニホ" {
                break;
            }
        }
    }
    assert_eq!(selected, "ニホ");

    // Move to the tail and back: the head selection must be preserved.
    engine.process_key(&press_key(Keysym::RIGHT));
    let result = engine.process_key(&press_key(Keysym::LEFT));
    assert!(result.consumed);
    if let InputState::Conversion { candidates, .. } = &engine.state {
        assert_eq!(candidates.selected_text(), Some("ニホ"));
    } else {
        panic!("should be back in Conversion focused on the head");
    }

    let result = engine.process_key(&press_key(Keysym::RETURN));
    assert_eq!(committed_text(&result).as_deref(), Some("ニホん"));
}

#[test]
fn test_focus_move_is_noop_at_edges() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));

    // ← while already on the head: consumed no-op.
    let result = engine.process_key(&press_key(Keysym::LEFT));
    assert!(result.consumed);
    assert_eq!(engine.preedit().unwrap().text(), "にほん");

    // → twice: second one is a consumed no-op on the tail.
    engine.process_key(&press_key(Keysym::RIGHT));
    let result = engine.process_key(&press_key(Keysym::RIGHT));
    assert!(result.consumed);
    assert_eq!(engine.preedit().unwrap().text(), "にほん");
}

#[test]
fn test_escape_after_focus_move_restores_full_reading() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));
    engine.process_key(&press_key(Keysym::RIGHT));

    engine.process_key(&press_key(Keysym::ESCAPE));
    assert!(matches!(engine.state, InputState::Composing { .. }));
    assert_eq!(engine.preedit().unwrap().text(), "にほん");
}

#[test]
fn test_escape_after_resize_restores_full_reading() {
    let mut engine = InputMethodEngine::new();
    type_str(&mut engine, "nihonn");
    engine.process_key(&press_key(Keysym::SPACE));
    engine.process_key(&press_shift_key(Keysym::LEFT));

    engine.process_key(&press_key(Keysym::ESCAPE));
    assert!(matches!(engine.state, InputState::Composing { .. }));
    assert_eq!(engine.preedit().unwrap().text(), "にほん");
}
