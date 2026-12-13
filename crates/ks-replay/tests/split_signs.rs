//! Keys off a word's end that are signs in the other layout are split off it, and the model is asked about the word
//! without them (`replayed_signs`): `руддщб` is `hello,`. A short token Russian text writes whole is a word as it is:
//! `вшэ` ends with the key of `'`, and asked about as `вш` it came out `di'`.
#![cfg(any(not(debug_assertions), coverage))]

use std::sync::{Arc, Mutex};

use ks_backend::KeyEvent;
use ks_config::constants::DETECTION_EARLY_SWITCH;
use ks_context::{ContextAction, ContextPrediction};
use ks_replay::harness::{Bundle, KEYS};

const ENGLISH: usize = 0;
const RUSSIAN: usize = 1;

/// What the model is asked about while `text` is typed with the keys of a layout, it keeping every word.
fn asked(bundle: &mut Bundle, layout: usize, text: &str) -> Vec<String> {
    let group = i32::from(layout == RUSSIAN);
    let mut session = bundle.session("app", group, Vec::new());
    session.core.settings.write(DETECTION_EARLY_SWITCH, false, false).expect("in memory");
    let originals = Arc::new(Mutex::new(Vec::new()));
    let seen = originals.clone();
    session.core.context_policy.model.as_mut().expect("a model").answer = Some(Arc::new(move |item| {
        seen.lock().expect("not poisoned").push(item.original.clone());
        ContextPrediction { action: ContextAction::Keep, probability: 1.0, probabilities: [1.0, 0.0, 0.0, 0.0], model_version: "test".to_owned(), supported: true }
    }));
    for character in text.chars() {
        let key = KEYS.iter().find(|key| key.characters[layout] == character).unwrap_or_else(|| panic!("no key types {character:?}"));
        let strings = key.strings();
        session.tap(KeyEvent {
            pressed: true,
            keycode: key.keycode,
            key_name: key.characters[0].to_string(),
            character: strings[layout].clone(),
            characters: strings,
            group,
            ..KeyEvent::default()
        });
    }
    session.idle(1.0);
    assert_eq!(session.backend.text().iter().collect::<String>(), text, "kept as typed");
    session.core.context_policy.model.as_mut().expect("a model").answer = None;
    bundle.give_back(session);
    let asked = originals.lock().expect("not poisoned").clone();
    asked
}

#[test]
fn a_short_token_russian_text_writes_whole_is_asked_about_whole() {
    let mut bundle = Bundle::load(None);
    let whole = asked(&mut bundle, RUSSIAN, "поступил в вшэ ");
    assert!(whole.contains(&"вшэ".to_owned()), "{whole:?}");
    assert!(!whole.contains(&"вш".to_owned()), "{whole:?}");
    // A token no table counts still loses the signs off its end: `руддщб` is asked about as `руддщ` (`hello`).
    let split = asked(&mut bundle, RUSSIAN, "руддщб ");
    assert!(split.contains(&"руддщ".to_owned()), "{split:?}");
    bundle.clean();
}

/// A Russian word whose last letter is a sign of the English layout, in a form the lexicon lacks: `cthdbcf[` is `сервисах`,
/// not `сервиса[`, and `utythfwb.` is `генерацию`, not `генераци.`. A sign that is one is split off as before.
#[test]
fn a_word_of_the_other_layout_is_not_cut_at_its_last_letter() {
    let mut bundle = Bundle::load(None);
    let mut last = |text: &str| asked(&mut bundle, ENGLISH, text).pop().expect("a question");
    for whole in ["cthdbcf[", "utythfwb."] {
        assert_eq!(last(&format!("{whole} ")), whole);
    }
    for (typed, word) in [("ghbdtn. ", "ghbdtn"), ("list[ ", "list")] {
        assert_eq!(last(typed), word);
    }
    bundle.clean();
}
