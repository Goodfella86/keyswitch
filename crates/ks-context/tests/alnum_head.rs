//! The letters-and-digits head's class with a comma or a full stop at the end of the Latin reading: `шзм6б`, typed for
//! `ipv6,` before the rest of a Russian sentence, is asked and read as `шзм6` for `ipv6`. A token too rare to be counted
//! whole is asked by its pattern or by a reading earlier in the text, and the head reads both and the family of its letter.

use ks_backend::{FieldContext, FieldRole};
use ks_context::constants::{ALNUM_CAPITAL_NAME_SUFFIX, ALNUM_FEATURE_PREFIX};
use ks_context::context_action_features::{alnum_evidence, alnum_pattern, alnum_question, capital_name, general_pattern, general_token, without_trailing_sign};
use ks_context::context_model::{ContextEvidence, TermTables, ALNUM_ALPHABETS, ALNUM_GENERAL_CYRILLIC};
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
    assert_eq!(
        ALNUM_ALPHABETS,
        ["cyrillic", "cyrillic_pattern", "general_cyrillic", "general_cyrillic_pattern", "general_latin", "general_latin_pattern", "latin", "latin_pattern"]
    );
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
    // Nor does a rare whole count in Latin ask a Russian unit: `10k` and `5n` are counted, and Russian text writes `л` and
    // `т` after other digits, so `10л` and `5т` stay with the refusal too.
    for (typed, latin) in [("10л", "10k"), ("100л", "100k"), ("5т", "5n")] {
        assert_eq!(alnum_question(typed, latin, before, &tables()), Ok(false), "{typed}");
    }
    assert_eq!(alnum_question("10л", "10k", "сначала поставь 10k, потом ", &tables()), Ok(true));
    // The same for a letter before its digits: `v10` is counted, `м10` is a bolt, and Russian text writes `м` with one
    // digit. A unit of one letter whose pattern both scripts write (`##ч`, `##x`) needs its Latin reading counted whole.
    assert_eq!(alnum_question("м10", "v10", before, &tables()), Ok(false));
    assert_eq!(alnum_question("м4", "v4", before, &tables()), Ok(true));
    assert_eq!(alnum_question("21ч", "21x", "пункт выдачи до ", &tables()), Ok(false));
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
    // Asked again, the token is read with the order of its whole counts and of its pattern's, of either text.
    let added: Vec<&String> = again.difference(&first).collect();
    assert_eq!(added.len(), 5, "{added:?}");
    assert!(again.contains("revisit"), "{again:?}");
    for order in ["whole", "pattern_ratio", "there", "pattern_there"] {
        assert_eq!(added.iter().filter(|name| name.starts_with(&format!("revisit:{order}:"))).count(), 1, "{added:?}");
    }
}

/// The order of magnitude the features name once under `kind`, read alone.
fn order(names: &BTreeSet<String>, kind: &str) -> i64 {
    let read: Vec<&str> = names.iter().filter_map(|name| name.strip_prefix(kind)).filter(|rest| !rest.contains(':')).collect();
    assert_eq!(read.len(), 1, "{kind} {names:?}");
    read[0].parse().expect("an order of magnitude")
}

#[test]
fn a_name_general_text_alone_writes_is_told_from_the_keys_of_a_latin_one() {
    // ru.stackoverflow writes neither the console `пс5` nor `зы5`, the keys of `ps5`: its counts read both as no Russian
    // token. General text writes the first and not the second.
    let before = "купил себе ";
    let (typed, keys) = (head("пс5", "gc5", before), head("зы5", "ps5", before));
    assert!(order(&typed, "whole:") <= 0 && order(&keys, "whole:") <= 0, "{typed:?} {keys:?}");
    for kind in ["there:", "pattern_there:"] {
        assert!(order(&typed, kind) > 0 && order(&keys, kind) < 0, "{kind} {typed:?} {keys:?}");
    }
    // A name of one capital letter is counted there as it is written: the road `М4` speaks for `М4` and not for `м4`.
    assert_eq!((general_token("М4"), general_token("м4"), general_token("ПС5")), ("М4".to_owned(), "м4".to_owned(), "пс5".to_owned()));
    assert_eq!((general_pattern("М4"), general_pattern("ПС5")), ("М#".to_owned(), "пс#".to_owned()));
    let shipped = tables();
    let counted = shipped.alnum().expect("the table").alphabet(ALNUM_GENERAL_CYRILLIC);
    assert!(counted.count("М4") > counted.count("м4"));
}

#[test]
fn the_letters_after_digits_are_read_as_a_family_and_a_token_no_text_writes_is_said_so() {
    // Litres are written after many numbers: a number no text counts with them is still read by its letter. The keys of
    // `gb` end no Russian token of digits.
    let (litres, keys) = (head("737л", "737k", "купил бак на "), head("737пи", "737gb", "купил диск на "));
    assert!(litres.iter().any(|name| name.starts_with("trail:") && !name.starts_with("trail:0:")), "{litres:?}");
    assert!(keys.iter().any(|name| name.starts_with("trail:0:") && !name.starts_with("trail:0:0")), "{keys:?}");
    assert!(order(&litres, "letters_there:") > order(&keys, "letters_there:") && order(&keys, "letters_there:") < 0, "{litres:?} {keys:?}");
    // The socket `am5` typed in the Russian layout: neither text counts `фь5` or `фь#`, and they count its Latin reading.
    // A name of several runs has no family.
    let (socket, console, named) = (head("фь5", "am5", "плата на "), head("пс5", "gc5", "купил себе "), head("ш9ц", "i9w", "поставь "));
    assert!(socket.contains("nowhere:1") && socket.iter().any(|name| name.starts_with("nowhere:1:") && !name.contains(":after:")), "{socket:?}");
    assert!(console.contains("nowhere:0") && !console.contains("nowhere:1"), "{console:?}");
    assert!(named.contains("letters_there:none") && named.contains("lead:none"), "{named:?}");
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
    // So the Russian side of every count is the token with its last letter: read without it, `2т` counted nowhere stood
    // against `2n`, and a disk of `2тб` became `2n,`.
    for counted in ["token:", "pattern:"] {
        let read: Vec<&String> = unit.iter().filter(|name| name.starts_with(counted)).collect();
        assert!(!read.is_empty() && !read.iter().any(|name| name.starts_with(&format!("{counted}0:"))), "{read:?}");
    }
    assert!(head("2тб", "2n,", "купил диск 2тб и ещё ").contains("echo:0:1"));
}

#[test]
fn a_name_of_one_capital_letter_and_digits_is_read_apart_from_the_same_keys_typed_small() {
    for (token, named) in [("М4", true), ("Т34", true), ("3А", true), ("м4", false), ("3а", false), ("М", false), ("М4а", false), ("4МА", false), ("ИПВ6", false), ("", false)] {
        assert_eq!(capital_name(token), named, "{token}");
    }
    // `М4` is a road and `м4` the keys of `v4`: no feature of one is the other's, so a lesson of one is none of the other.
    let before = "на этой неделе ";
    let (road, version) = (head("М4", "V4", before), head("м4", "v4", before));
    assert!(road.iter().all(|name| name.ends_with(ALNUM_CAPITAL_NAME_SUFFIX)), "{road:?}");
    assert!(version.contains("bias") && road.is_disjoint(&version), "{version:?}");
    // With a full stop typed as `ю` after it the name is the same one.
    assert!(head("М4ю", "V4.", before).contains(&format!("bias{ALNUM_CAPITAL_NAME_SUFFIX}")));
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
