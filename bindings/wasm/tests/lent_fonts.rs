//! Text is set in the fonts installed where the host runs (regressions/issue-computer-fonts): the design
//! names its families, takes the files the host lends (engine contract E9b), is drawn again in them and
//! lists what the host can lend. A text that sizes itself, measured before its font came, is measured again
//! with no step to undo. A test binary of its own, in one test: lent fonts are the process's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use kition_design_kit::DesignDocument;
use kition_design_text::package;
use kition_fontbook::testing::{TestFont, collection};
use kition_kit::KitDocument;
use kition_kit::fonts::{FontFamilyEntry, FontFile, FontUse};
use serde_json::{Value, json};

const CHINESE: &str = "\u{4e2d}\u{6587}\u{6807}\u{9898}";
const KOREAN: &str = "\u{c548}\u{b155}";
/// The family of the test's Chinese font as the person's computer names it.
const SONG: &str = "\u{6d4b}\u{8bd5}\u{5b8b}\u{4f53}";
const DROID: &str = "fonts/droid-sans-fallback/DroidSansFallbackFull.ttf";

fn font(font_family: &str, weight: u16, italic: bool) -> FontUse {
    FontUse { font_family: font_family.into(), weight: Some(weight), italic: Some(italic) }
}

fn design() -> DesignDocument {
    DesignDocument::create("Fonts.kdesign", 600, 300).unwrap()
}

/// Adds a text that sizes itself in a font; answers its id.
fn write(doc: &mut DesignDocument, text: &str, y: u32, family: &str, style: &str) -> Value {
    let props = json!({ "fontFamily": family, "fontStyle": style, "fontSize": 40 });
    doc.execute("text.add", json!({ "text": text, "x": 10, "y": y, "props": props })).unwrap()["id"].clone()
}

/// The frame the texts are on, whose corner is the canvas's origin: the document's own is off it, in
/// the empty margin around the page.
fn pixels(doc: &DesignDocument) -> Vec<u8> {
    let area = doc.area();
    doc.render(-area.x, -area.y, 1.0, 600, 300).unwrap()
}

/// The pixels of a design whose one text is `text` in `family`, drawn now.
fn drawn_now(family: &str, text: &str) -> Vec<u8> {
    let mut doc = design();
    write(&mut doc, text, 100, family, "Regular");
    pixels(&doc)
}

/// The boxes the design stores for its layers.
fn boxes(doc: &DesignDocument) -> Vec<Value> {
    fn walk(layer: &Value, found: &mut Vec<Value>) {
        found.push(json!([layer["name"], layer["x"], layer["y"], layer["width"], layer["height"]]));
        layer["children"].as_array().into_iter().flatten().for_each(|child| walk(child, found));
    }
    let mut found = Vec::new();
    doc.inspect().unwrap()["tree"].as_array().unwrap().iter().for_each(|layer| walk(layer, &mut found));
    found
}

fn fonts(doc: &mut DesignDocument, params: Value) -> Vec<Value> {
    doc.execute("text.fonts", params).unwrap().as_array().unwrap().clone()
}

fn lend(fonts: &[(&[u8], &[u32])]) -> usize {
    DesignDocument::add_fonts(fonts.iter().map(|(bytes, indices)| FontFile { bytes: bytes.to_vec(), indices: indices.to_vec() }).collect())
}

#[test]
fn text_is_set_in_the_fonts_the_host_lends() {
    package::fonts_from_package();
    let mut doc = design();

    // The families the text names, each with its weights and slants, in a file opened again too.
    write(&mut doc, CHINESE, 20, SONG, "Regular");
    let heavy = write(&mut doc, "Report", 120, "Test Sans", "Bold Italic");
    let named = [font(SONG, 400, false), font("Test Sans", 700, true)];
    assert!(named.iter().all(|font| doc.font_families().contains(font)), "{:?}", doc.font_families());
    let file = doc.save_file(None).unwrap();
    doc.mark_saved();
    let opened = DesignDocument::open("Fonts.kdesign", &file).unwrap();
    assert!(named.iter().all(|font| opened.font_families().contains(font)), "{:?}", opened.font_families());
    // The editor lists the styles of the selected text's family: all of them are asked for.
    doc.execute("select.set", json!({ "ids": [heavy] })).unwrap();
    assert!(doc.font_families().contains(&FontUse::family("Test Sans")));

    // The fonts a command measures its text with, before it runs.
    let of_command = |doc: &DesignDocument, command: &str, params: Value| doc.command_fonts(command, &params);
    assert_eq!(of_command(&doc, "text.style", json!({ "id": heavy, "fontFamily": "Test Serif" })), [FontUse::family("Test Serif")]);
    assert!(of_command(&doc, "text.style", json!({ "id": heavy, "fontStyle": "Regular" })).contains(&FontUse::family("Test Sans")));
    assert!(of_command(&doc, "text.style", json!({ "id": heavy, "fontFamily": "Inter" })).is_empty(), "the kit has it");
    assert!(of_command(&doc, "node.set", json!({ "id": heavy, "props": { "opacity": 0.5 } })).is_empty());

    // What the host has is there to choose before text names it.
    let entry =
        |name: &str, local: &[&str]| FontFamilyEntry { font_family: name.into(), local_names: local.iter().map(|name| (*name).to_owned()).collect() };
    DesignDocument::set_font_families(&[entry("Test Song", &[SONG]), entry("Test Sans", &[]), entry("NanumGothic", &[])]);
    let offered = fonts(&mut doc, json!({}));
    assert!(offered.contains(&json!("Test Song")) && offered.contains(&json!("Test Sans")), "{offered:?}");
    assert_eq!(offered.iter().filter(|family| **family == json!("NanumGothic")).count(), 1);

    let elsewhere = [("Inter", "Report 0"), ("No Such Family", "Report 0")].map(|(family, text)| drawn_now(family, text));
    let (stand_in, drawn, revision, steps) =
        (boxes(&doc), pixels(&doc), doc.revision(), doc.session().undo_depth_in(kition_kit::kdm::UndoScope::Person));
    assert!(!doc.dirty());

    // One face of a collection, found by its Chinese name.
    let song = collection(&[TestFont::new("Test Hei"), TestFont::new("Test Song").named(SONG).chars(CHINESE).advance(900)]);
    let sans = TestFont::new("Test Sans").style("Bold Italic", 700, true).advance(777).build();
    let nanum = TestFont::new("NanumGothic").chars(KOREAN).build();
    let lent: [(&[u8], &[u32]); 3] = [(&song, &[1]), (&sans, &[]), (&nanum, &[])];
    assert_eq!(lend(&lent), 3);
    assert_eq!(lend(&lent), 0, "lent again");
    doc.resources_came();

    // The text is drawn in them, in a box of their measure, with no step to undo and nothing to save.
    assert!(doc.revision() > revision);
    assert!(pixels(&doc) != drawn);
    assert!(boxes(&doc) != stand_in);
    assert_eq!(doc.session().undo_depth_in(kition_kit::kdm::UndoScope::Person), steps);
    assert!(!doc.dirty(), "a saved design stays saved");
    let (revision, fitted) = (doc.revision(), boxes(&doc));
    doc.resources_came();
    assert_eq!((doc.revision(), boxes(&doc)), (revision, fitted.clone()), "nothing waits any more");
    let mut anew = design();
    write(&mut anew, CHINESE, 20, "Test Song", "Regular");
    write(&mut anew, "Report", 120, "Test Sans", "Bold Italic");
    assert_eq!(boxes(&anew), fitted, "as if the fonts had been there, by either name");
    assert!(pixels(&anew) == pixels(&doc));
    // Undo takes back the last text, and the box stays right after a redo.
    assert!(doc.undo().unwrap().0 && doc.redo().unwrap().0);
    assert!(pixels(&doc) == pixels(&anew));

    // The styles are listed as they are, and a face the host did not lend is not there.
    assert_eq!(fonts(&mut doc, json!({ "family": "Test Sans" })), [json!("Bold Italic")]);
    assert_eq!(fonts(&mut doc, json!({ "family": SONG })), [json!("Regular")]);
    assert!(!fonts(&mut doc, json!({})).contains(&json!("Test Hei")));
    assert!(doc.check().into_iter().all(|found| found.code != "design.font-substituted"), "every family is there");

    // A lent font draws no other text.
    assert!(elsewhere == [("Inter", "Report 0"), ("No Such Family", "Report 0")].map(|(family, text)| drawn_now(family, text)));

    // It goes before the kit's own of the same name, whose file is not asked for; a character it lacks is
    // drawn with the kit's.
    let mut own = design();
    write(&mut own, KOREAN, 20, "NanumGothic", "Regular");
    let file = own.save_file(None).unwrap();
    write(&mut own, "\u{6c38}\u{548c}", 120, "NanumGothic", "Regular");
    let lacking = own.save_file(None).unwrap();
    for (file, wanted) in [(file, vec![]), (lacking, vec![DROID.to_owned()])] {
        package::fonts_from_package();
        let opened = DesignDocument::open("Fonts.kdesign", &file).unwrap();
        pixels(&opened);
        assert_eq!(opened.package_resources(), wanted);
    }
}
