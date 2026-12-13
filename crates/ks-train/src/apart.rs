//! Names and units general text writes apart from their number and a chat writes joined: `Ту-144`, `кв. 17` and `172 см`
//! are typed as `ту144`, `кв17` and `172см`, `GTX 1050` as `gtx1050`. News, web and encyclopedia sentences hold hardly any
//! such token joined, so neither the table of letters and digits nor the frames of its head knew them. Counted apart from
//! their number, they tell which letters Russian text numbers (`ту`, `см`) and which Latin ones do (`gtx`), and the same
//! sentences with the word joined to its number are typed for the head to learn from.
use ks_cast::To as _;
use crate::mixed::draw;
use ks_context::constants::ALNUM_HEAD_MAX_CHARACTERS;
use ks_context::context_action_features::{apart_name, apart_unit};
use ks_context::context_model::TERM_EDGE_SIGNS;
use ks_text::pystr;
use std::collections::{BTreeMap, HashMap};

/// The letters of a name or a unit: one of them, or more than a token of the head's class leaves beside a digit, is none.
const WORD_LETTERS: std::ops::RangeInclusive<usize> = 2..=ALNUM_HEAD_MAX_CHARACTERS - 1;
const NUMBER_DIGITS: std::ops::RangeInclusive<usize> = 1..=4;
/// Without a hyphen, a word is a name or a unit if it stands by a number at least in one of this many of its places: `см`
/// does in three of five, `на` in one of fifty.
const WRITTEN_WITH_NUMBERS_ONE_IN: i64 = 3;
/// About how many sentences teach one name or unit: `год` stands by a number in two sentences of a hundred, and the whole
/// pool would otherwise be sentences with years.
const SENTENCES_PER_WORD: i64 = 60;
const DRAW_SCALE: u64 = 1_000_000;

/// How a name or a unit stands apart from its number.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Gap {
    /// `Ту-144`, `20-ти`: said with the number, whatever the word.
    Hyphen,
    /// `кв. 17`: an abbreviation before its number.
    Dot,
    /// `172 см`, `GTX 1050`.
    Space,
}

/// A name or a unit apart from its number: the tokens it takes from its first one, and how it is written joined.
struct Place {
    letters: String,
    name: bool,
    gap: Gap,
    tokens: usize,
    joined: String,
}

/// The signs before a token's core, the core and the signs after it.
fn parts_of(token: &str) -> (&str, &str, &str) {
    let core = pystr::strip_chars(token, TERM_EDGE_SIGNS);
    let (before, after) = token.split_once(core).unwrap_or(("", token));
    (before, core, after)
}

fn word(core: &str) -> bool {
    WORD_LETTERS.contains(&core.chars().count())
        && (core.chars().all(|c| c.is_ascii_alphabetic()) || core.chars().all(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё')))
}

fn number(core: &str) -> bool {
    NUMBER_DIGITS.contains(&core.len()) && core.chars().all(|c| c.is_ascii_digit()) && !core.starts_with('0')
}

/// The name or the unit at a token, written apart from its number and no longer joined than a token of the head's class.
fn place_at(tokens: &[&str], index: usize) -> Option<Place> {
    let (before, core, after) = parts_of(tokens[index]);
    let found = |letters: &str, name: bool, gap: Gap, taken: usize, joined: String| {
        (pystr::strip_chars(&joined, TERM_EDGE_SIGNS).chars().count() <= ALNUM_HEAD_MAX_CHARACTERS)
            .then(|| Place { letters: pystr::casefold(letters), name, gap, tokens: taken, joined })
    };
    if let Some((left, right)) = core.split_once('-') {
        let name = word(left) && number(right);
        let unit = number(left) && word(right);
        if !(name || unit) {
            return None;
        }
        return found(if name { left } else { right }, name, Gap::Hyphen, 1, format!("{before}{left}{right}{after}"));
    }
    let (next_before, next, next_after) = parts_of(tokens.get(index + 1)?);
    if !next_before.is_empty() {
        return None;
    }
    let joined = || format!("{before}{core}{next}{next_after}");
    if word(core) && number(next) {
        return match after {
            "." => found(core, true, Gap::Dot, 2, joined()),
            // A Russian word before a number is seldom its name (`до 5`, `в мае 2017`), a Latin one mostly is.
            "" if core.is_ascii() => found(core, true, Gap::Space, 2, joined()),
            _ => None,
        };
    }
    // The last group of a longer number (`20 000 руб`) is no number of its own, nor is the second of two (`с 5 10 шт`).
    let after_number = index.checked_sub(1).is_some_and(|previous| pystr::strip_chars(tokens[previous], TERM_EDGE_SIGNS).chars().all(|c| c.is_ascii_digit()));
    (number(core) && after.is_empty() && word(next) && !after_number).then(|| found(next, false, Gap::Space, 2, joined()))?
}

/// The places of names and units in general text, and how often their words stand anywhere.
#[derive(Default)]
pub struct Apart {
    places: HashMap<(String, bool, Gap), i64>,
    /// How often a word is written at all, and how often with a full stop after it: what a place without a hyphen is
    /// measured against.
    words: HashMap<(String, bool), i64>,
}

impl Apart {
    pub fn add(&mut self, text: &str) {
        let tokens = pystr::split(text);
        for index in 0..tokens.len() {
            let (_, core, after) = parts_of(tokens[index]);
            if word(core) {
                let letters = pystr::casefold(core);
                if after.starts_with('.') {
                    *self.words.entry((letters.clone(), true)).or_insert(0) += 1;
                }
                *self.words.entry((letters, false)).or_insert(0) += 1;
            }
            if let Some(place) = place_at(&tokens, index) {
                *self.places.entry((place.letters, place.name, place.gap)).or_insert(0) += 1;
            }
        }
    }

    /// How often the word stands apart from its number as a name or as a unit, in the ways it is mostly written there.
    fn written(&self, letters: &str, name: bool, gap: Gap) -> i64 {
        let count = self.places.get(&(letters.to_owned(), name, gap)).copied().unwrap_or(0);
        let everywhere = || self.words.get(&(letters.to_owned(), gap == Gap::Dot)).copied().unwrap_or(0);
        if gap == Gap::Hyphen || count * WRITTEN_WITH_NUMBERS_ONE_IN >= everywhere() { count } else { 0 }
    }

    fn count(&self, letters: &str, name: bool) -> i64 {
        [Gap::Hyphen, Gap::Dot, Gap::Space].iter().map(|&gap| self.written(letters, name, gap)).sum()
    }

    /// The names (`ту#`) and the units (`#см`) with their counts, those in Latin letters first, then those in Russian ones.
    #[must_use]
    pub fn table(&self) -> [BTreeMap<String, i64>; 2] {
        let mut sections = [BTreeMap::new(), BTreeMap::new()];
        for (letters, name, _) in self.places.keys() {
            let key = if *name { apart_name(letters) } else { apart_unit(letters) };
            sections[usize::from(!letters.is_ascii())].insert(key, self.count(letters, *name));
        }
        sections
    }

    /// The text with every name and unit joined to its number, if the draw takes it for one of them: a word of `n` places
    /// takes about `SENTENCES_PER_WORD` of its sentences.
    #[must_use]
    pub fn joined(&self, text: &str) -> Option<String> {
        let tokens = pystr::split(text);
        let (mut written, mut taken) = (Vec::with_capacity(tokens.len()), false);
        let mut index = 0;
        while index < tokens.len() {
            let place = place_at(&tokens, index).filter(|place| self.written(&place.letters, place.name, place.gap) > 0);
            let Some(place) = place else {
                written.push(tokens[index].to_owned());
                index += 1;
                continue;
            };
            let share = draw(&format!("apart:{}:{text}", place.letters)) % DRAW_SCALE;
            taken |= share.to::<i64>() * self.count(&place.letters, place.name) < SENTENCES_PER_WORD * DRAW_SCALE.to::<i64>();
            written.push(place.joined);
            index += place.tokens;
        }
        taken.then(|| written.join(" "))
    }
}
