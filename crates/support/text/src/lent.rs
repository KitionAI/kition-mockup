//! The fonts installed where the host runs, which it lends (Kition platform E9b): a page and the headless
//! program never look for one themselves. A lent face draws only text that names its family, by any name
//! the font has ("SimSun" and "宋体" are one), and goes before a font of the kit with the same
//! name. A character it lacks is drawn as in every other font, with one of the kit's, so a design looks the
//! same whatever was open before it.
//!
//! A text that sizes itself keeps its measured box in the design. A command waits for the fonts it names; a
//! box measured before its font came is noted ([`measured_without`]), to be measured again.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, MutexGuard, PoisonError};

use kition_fontbook::{Face, Family, Fontbook};
use kition_mockup_doc::{Node, NodeKind, TextData};

use crate::fontdb::raw_db;

/// The faces lent and the families that can be, for the life of the process.
static BOOK: Fontbook = Fontbook::new();
/// The boxes measured of texts while a font they name was not here, by the text.
static MEASURED: Mutex<Option<HashMap<u64, Measured>>> = Mutex::new(None);
/// How many of them are kept: a font comes soon after a text was set in it.
const MAX_MEASURED: usize = 20_000;

/// A box measured in a stand-in: its size, and how many faces were lent by then.
struct Measured {
    size: (f64, f64),
    faces: usize,
}

/// Adds the font files the host lent, each with the indices of its faces to add (every one when it lists
/// none), all at once. Answers how many faces were new.
pub fn add(files: Vec<(Vec<u8>, Vec<u32>)>) -> usize {
    let added = BOOK.lend(files);
    if added > 0 {
        raw_db().write().unwrap_or_else(PoisonError::into_inner).take_lent(&faces());
        crate::clear_layout_cache();
    }
    added
}

/// The families the host can lend, each with the names it has in other languages.
pub fn set_lendable(families: impl IntoIterator<Item = (String, Vec<String>)>) {
    BOOK.set_lendable(families.into_iter().map(|(name, local_names)| Family { name, local_names }).collect());
}

/// The faces lent, in the order they came.
pub(crate) fn faces() -> Vec<&'static Face> {
    BOOK.faces()
}

/// The families the host can lend, by the name it lists each with.
pub(crate) fn lendable() -> Vec<String> {
    BOOK.lendable().into_iter().map(|family| family.name).collect()
}

/// Whether text of `family` may be drawn with a face the host lends: it can lend the family, or no font
/// that is here has the name.
pub fn may_come(family: &str) -> bool {
    !family.trim().is_empty() && (BOOK.can_lend(family) || !crate::has_family(family))
}

/// Whether the host lent a face of `family`.
pub(crate) fn has(family: &str) -> bool {
    BOOK.faces().iter().any(|face| face.is_named(family))
}

/// Whether the faces lent have all of `text`: each family it names, with its characters.
pub fn draws(text: &TextData) -> bool {
    let faces = BOOK.faces();
    let has = |family: &str| faces.iter().any(|face| face.is_named(family) && text.characters.chars().all(|c| c.is_whitespace() || face.covers(c)));
    !faces.is_empty() && std::iter::once(&text.style).chain(text.runs.iter().map(|run| &run.style)).all(|style| has(&style.font_family))
}

fn measured() -> MutexGuard<'static, Option<HashMap<u64, Measured>>> {
    MEASURED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What tells one text from another in what it measures.
fn key(text: &TextData) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.characters.hash(&mut hasher);
    for style in std::iter::once(&text.style).chain(text.runs.iter().map(|run| &run.style)) {
        (&style.font_family, &style.font_style, style.font_size.to_bits()).hash(&mut hasher);
    }
    hasher.finish()
}

fn lacks_a_font(text: &TextData) -> bool {
    std::iter::once(&text.style).chain(text.runs.iter().map(|run| &run.style)).any(|style| !crate::has_family(&style.font_family))
}

/// The box of `text` was measured as `size`: noted when a font it names is not here.
pub(crate) fn was_measured(text: &TextData, size: (f64, f64)) {
    if !lacks_a_font(text) {
        return;
    }
    let mut measured = measured();
    let boxes = measured.get_or_insert_default();
    if boxes.len() >= MAX_MEASURED {
        boxes.clear();
    }
    boxes.insert(key(text), Measured { size, faces: faces().len() });
}

/// Whether the box of text layer `n` was measured while a font it names was not here, and the host lent
/// fonts since.
pub fn measured_without(n: &Node) -> bool {
    let NodeKind::Text(text) = &n.kind else { return false };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let is_its = |measured: &Measured| measured.faces < faces().len() && near(measured.size.0, n.width) && near(measured.size.1, n.height);
    measured().as_ref().and_then(|boxes| boxes.get(&key(text))).is_some_and(is_its)
}
