//! The letters-and-digits head's class with a comma or a full stop at the end of the Latin reading: `шзм6б`, typed for
//! `ipv6,` before the rest of a Russian sentence, is asked and read as `шзм6` for `ipv6`. A token too rare to be counted
//! whole is asked by its pattern or by a reading earlier in the text, and the head reads both and the family of its letter.

use ks_backend::{FieldContext, FieldRole};
use ks_context::constants::ALNUM_FEATURE_PREFIX;
use ks_context::context_action_features::{alnum_evidence, alnum_pattern, alnum_question, without_trailing_sign};
use ks_context::context_model::{ContextEvidence, TermTables, ALNUM_ALPHABETS};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn tables() -> TermTables {
    TermTables::load(&PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../resources/models"))).expect("the shipped tables")
}

/// The head's features of a token typed in the Russian layout after `before`, without their prefix.
fn head(original: &str, alternative: &str, before: &str) -> BTreeSet<String> {
    let mut field = FieldContext::new("firefox", "1");
    before.clone_into(&mut field.before);
    field.role = FieldRole::Text;
    let item = ContextEvidence::new(original, alternative, 1, field);
    let pairs = alnum_evidence(&item, &tables()).expect("the head's evidence");
    pairs.iter().map(|(name, _)| name.strip_prefix(ALNUM_FEATURE_PREFIX).expect("the head's prefix").to_owned()).collect()
}

#[test]
fn a_token_too_rare_to_be_counted_whole_is_asked_by_its_pattern_or_an_earlier_reading() {
    assert_eq!(ALNUM_ALPHABETS, ["cyrillic", "cyrillic_pattern", "latin", "latin_pattern"]);
    assert_eq!(alnum_pattern("З93"), "з##");
    assert_eq!(alnum_pattern("p93"), "p##");
    let before = "на этой неделе вышла версия ";
    // The table counts `p##` and neither `з93` nor `p93` whole.
    assert_eq!(alnum_question("з93", "p93", before, &tables()), Ok(true));
    // Neither `ш9ц` nor `i9w` is counted whole or by its pattern: only either reading earlier in the text asks it.
    assert_eq!(alnum_question("ш9ц", "i9w", before, &tables()), Ok(false));
    assert_eq!(alnum_question("ш9ц", "i9w", "сначала поставь i9w, потом ", &tables()), Ok(true));
    assert_eq!(alnum_question("ш9ц", "i9w", "сначала поставь ш9ц, потом ", &tables()), Ok(true));
    // Russian text writes `т` with digits (`т#`): `т93` is not asked by its pattern alone, which `n##` is counted by, and
    // stays with the lone-letter refusal; an earlier reading still asks it.
    assert_eq!(alnum_question("т93", "n93", before, &tables()), Ok(false));
    assert_eq!(alnum_question("т93", "n93", "сначала поставь n93, потом ", &tables()), Ok(true));
    // Russian text writes `л` after digits (`#л`) but not after two (`##л`): `90л` is a Russian unit, not asked by the
    // `##k` it shares with Latin text, and stays with the lone-letter refusal; a unit Russian text writes with as many
    // digits (`##кг`) is asked, and so is one counted whole in Latin (`3x`).
    let before = "купили бочку на ";
    assert_eq!(alnum_question("90л", "90k", before, &tables()), Ok(false));
    assert_eq!(alnum_question("90л", "90k", "сначала поставь 90k, потом ", &tables()), Ok(true));
    assert_eq!(alnum_question("10кг", "10ru", before, &tables()), Ok(true));
    assert_eq!(alnum_question("3ч", "3x", before, &tables()), Ok(true));
    // Russian text writes `щ` after no digits: `5щ` is no Russian unit, and the `#o` of Latin text asks it. Digits after the
    // letters again (`9л9`) are not the shape of a unit, and no pattern counts that token.
    assert_eq!(alnum_question("5щ", "5o", before, &tables()), Ok(true));
    assert_eq!(alnum_question("9л9", "9k9", before, &tables()), Ok(false));
}

#[test]
fn a_question_asked_again_is_read_as_one() {
    let read = |revisit: bool| {
        let mut field = FieldContext::new("firefox", "1");
        "адрес ".clone_into(&mut field.before);
        field.role = FieldRole::Text;
        let mut item = ContextEvidence::new("з93", "p93", 1, field);
        item.revisit = revisit;
        let pairs = alnum_evidence(&item, &tables()).expect("the head's evidence");
        pairs.iter().map(|(name, _)| name.strip_prefix(ALNUM_FEATURE_PREFIX).expect("the head's prefix").to_owned()).collect::<BTreeSet<_>>()
    };
    let (first, again) = (read(false), read(true));
    assert!(!first.iter().any(|name| name.starts_with("revisit")), "{first:?}");
    // Asked again, the token is read with the order of its whole counts and of its pattern's.
    let added: Vec<&String> = again.difference(&first).collect();
    assert_eq!(added.len(), 3, "{added:?}");
    assert!(again.contains("revisit") && again.iter().any(|name| name.starts_with("revisit:whole:")) && again.iter().any(|name| name.starts_with("revisit:pattern_ratio:")), "{again:?}");
}

#[test]
fn the_head_reads_the_pattern_the_family_of_the_letter_and_an_earlier_reading() {
    let rare = head("з93", "p93", "на этой неделе вышла версия ");
    // No token Russian text writes opens with `з` and goes on in digits; many open with `p`.
    assert!(rare.iter().any(|name| name.starts_with("pattern:0:")) && !rare.contains("pattern:0:0"), "{rare:?}");
    assert!(rare.iter().any(|name| name.starts_with("lead:0:") && !name.starts_with("lead:0:0")), "{rare:?}");
    assert!(rare.contains("echo:0:0"), "{rare:?}");
    assert!(rare.iter().any(|name| name.starts_with("echo:0:0:after:")), "{rare:?}");
    assert!(rare.iter().any(|name| name.starts_with("pattern_ratio:-")), "{rare:?}");
    // A token of more letters than one has no family; a Latin reading typed earlier is an echo.
    let named = head("шзм6", "ipv6", "адрес ipv6 и ещё ");
    assert!(named.contains("lead:none") && named.contains("echo:1:0"), "{named:?}");
    let typed = head("ш9ц", "i9w", "сначала поставь ш9ц, потом ");
    assert!(typed.contains("echo:0:1") && typed.contains("pattern:0:0"), "{typed:?}");
}

#[test]
fn the_pattern_is_read_with_the_family_and_a_letter_read_as_a_sign_with_the_whole_token() {
    // The pattern of a token of one letter and digits is read with the family of its letter: `з` opens no Russian token,
    // `т` does (`т1`, `т2`), so the same uncounted pattern is two features.
    let lone = head("з93", "p93", "на этой неделе вышла версия ");
    let family = head("т93", "n93", "на этой неделе вышла версия ");
    let crossed = |names: &BTreeSet<String>| names.iter().filter(|name| name.starts_with("pattern:") && name.contains(":lead:")).cloned().collect::<Vec<_>>();
    assert!(crossed(&lone).len() == 1 && crossed(&family).len() == 1, "{lone:?} {family:?}");
    assert_ne!(crossed(&lone), crossed(&family));
    // `2тб` is asked as `2т` with a sign after it (`2n,`), and read whole as Russian text counts it.
    let unit = head("2тб", "2n,", "нужен диск на ");
    assert!(!unit.contains("signed:none") && unit.iter().any(|name| name.starts_with("signed:") && !name.starts_with("signed:0:0")), "{unit:?}");
    assert!(lone.contains("signed:none"), "{lone:?}");
}

#[test]
fn a_comma_or_a_full_stop_after_a_token_of_letters_and_digits_is_set_aside() {
    assert_eq!(without_trailing_sign("шзм6б", "ipv6,"), ("шзм6", "ipv6"));
    assert_eq!(without_trailing_sign("шзм6ю", "ipv6."), ("шзм6", "ipv6"));
    // No sign at the end, another sign, a sign typed as itself, nothing at all: as they are.
    for (original, alternative) in [("шзм6", "ipv6"), ("шзм6х", "ipv6["), ("12.", "12,"), ("", "")] {
        assert_eq!(without_trailing_sign(original, alternative), (original, alternative));
    }
    let before = "сервер работает с разными адресами, включая ";
    assert_eq!(alnum_question("шзм6б", "ipv6,", before, &tables()), Ok(true));
    assert_eq!(alnum_question("ч64б", "x64,", before, &tables()), Ok(true));
    // Digits alone once the sign is set aside are no member: `5б` names a class at school.
    assert_eq!(alnum_question("5б", "5,", "он учится в ", &tables()), Ok(false));
}
