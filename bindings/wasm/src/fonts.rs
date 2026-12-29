//! The fonts text is set in that the engine has not got, in a page and in the headless program: those
//! installed where the host runs, which it lends (Kition platform E9b, [`kition_mockup_text::lent`]), and
//! the files the kit brings (E9c, [`kition_mockup_text::package`]). Which of them the design's text needs
//! is asked for before anything is measured with them. A text that sizes itself keeps its measured box in
//! the file, so a command's text, and a file whose reader measures text, are looked through first; a box
//! measured while a lent font was on its way is measured again once it came.

use std::borrow::Cow;
use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use kition_kit::KitDocument;
use kition_kit::fonts::FontUse;
use kition_kit::kdm::Origin;
use kition_mockup_doc::{Document, NodeKind, VariableValue};
use kition_mockup_text::{lent, package};
use serde_json::{Value, json};

use crate::MockupDocument;

/// Every text the design stores: its text layers (the copies of library components too) with the
/// families they name, and the strings its variables hold.
fn texts(doc: &Document) -> impl Iterator<Item = &str> {
    let layers = doc.nodes().filter_map(|node| if let NodeKind::Text(text) = &node.kind { Some(text) } else { None });
    // A text that the fonts the host lent draw needs none of the kit's.
    let layers = layers.filter(|text| !lent::draws(text)).flat_map(|text| {
        let families = text.runs.iter().map(|run| run.style.font_family.as_str()).chain([text.style.font_family.as_str()]);
        families.chain([text.characters.as_str()])
    });
    let strings = doc.variables.variables.iter().flat_map(|variable| variable.values.values());
    layers.chain(strings.filter_map(|value| if let VariableValue::String(text) = value { Some(text.as_str()) } else { None }))
}

/// Every string in a command's parameters.
fn strings<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
    match value {
        Value::String(text) => found.push(text),
        Value::Array(items) => items.iter().for_each(|item| strings(item, found)),
        Value::Object(fields) => fields.values().for_each(|item| strings(item, found)),
        _ => {}
    }
}

/// The font families a command's parameters name.
fn families<'a>(params: &'a Value, found: &mut Vec<&'a str>) {
    match params {
        Value::Array(items) => items.iter().for_each(|item| families(item, found)),
        Value::Object(fields) => {
            found.extend(["fontFamily", "family"].iter().filter_map(|key| fields.get(*key)?.as_str()));
            fields.values().for_each(|item| families(item, found));
        }
        _ => {}
    }
}

/// Whether a command sets the weight or the slant of text, whose family may have a face for it that was not
/// lent yet.
fn sets_a_style(command: &str, params: &Value) -> bool {
    fn in_params(params: &Value) -> bool {
        match params {
            Value::Array(items) => items.iter().any(in_params),
            Value::Object(fields) => {
                let toggles = fields.get("command").and_then(Value::as_str).is_some_and(toggles_a_style);
                toggles || fields.contains_key("fontStyle") || fields.contains_key("fontWeight") || fields.values().any(in_params)
            }
            _ => false,
        }
    }
    toggles_a_style(command) || in_params(params)
}

fn toggles_a_style(command: &str) -> bool {
    matches!(command, "format.bold" | "format.italic" | "text.weightUp" | "text.weightDown")
}

/// Every face of a family: its styles are listed by the names they have.
fn whole<'a>(families: impl IntoIterator<Item = &'a str>) -> Vec<FontUse> {
    let mut uses = Vec::new();
    for family in families.into_iter().filter(|family| lent::may_come(family)) {
        let font = FontUse::family(family.trim());
        if !uses.contains(&font) {
            uses.push(font);
        }
    }
    uses
}

/// Whether `command` brings in text that its parameters do not show: layers of a library file or of
/// another app's clipboard, an earlier version of the design, what a plugin's or a widget's program
/// writes.
fn brings_hidden_text(command: &str, params: &Value) -> bool {
    match command {
        "edit.pasteDesignLayers" | "version.restore" | "version.preview" | "plugin.run" | "plugin.event" | "plugin.wasm" => true,
        "library.place" | "library.import" | "library.importVariable" | "library.setVariableMode" => true,
        "library.swap" | "library.swapAt" | "library.acceptUpdates" => true,
        "edit.paste" | "edit.pasteReplace" | "edit.pasteOver" => {
            params.get("html").and_then(Value::as_str).is_some_and(|html| html.contains(kition_mockup_engine::cmd::edit::CLIP_OPEN))
        }
        _ => command.starts_with("widget.") && command != "widget.list",
    }
}

/// Asks for what reading the file `name` measures its text with: an SVG's text is placed by its
/// width; a `.fig`, `.sketch` or REST file has instances laid out again, and its text is not
/// looked through before that. A design keeps the boxes in the file, and a picture has no text.
/// Answers the families that have not come.
fn want_for_file(name: &str, bytes: &[u8]) -> Vec<&'static str> {
    match crate::extension(name).as_str() {
        "svg" if !bytes.starts_with(&[0x1f, 0x8b]) => package::want_for([svg_text(bytes).as_ref()]),
        "svg" | "fig" | "sketch" | "json" => package::want_all(),
        _ => Vec::new(),
    }
}

/// An SVG's source with its numeric character references (`&#20013;`, `&#x4e2d;`) as characters.
fn svg_text(bytes: &[u8]) -> Cow<'_, str> {
    let text = String::from_utf8_lossy(bytes);
    if !text.contains("&#") {
        return text;
    }
    let referred = text.split("&#").skip(1).filter_map(|rest| {
        let number = rest.split(';').next()?;
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        char::from_u32(code)
    });
    let referred: String = referred.collect();
    Cow::Owned(text.into_owned() + &referred)
}

/// The files opening `name` needs before it is read ([`kition_kit::KitDocument::package_resources_to_open`]).
pub(crate) fn to_open(name: &str, bytes: &[u8]) -> Vec<String> {
    want_for_file(name, bytes);
    package::wanted()
}

impl MockupDocument {
    /// The files the design's text needs and the engine has not got: all of its text is looked
    /// through once it is open and after a change from outside, so a command that measures a text
    /// again finds its font there; what a command brings in was asked for before it ran.
    pub(crate) fn fonts_needed(&self) -> Vec<String> {
        if package::awaits()
            && !self.fonts_looked.replace(true)
            && let Ok(ds) = self.ds()
        {
            package::want_for(texts(&ds.doc));
        }
        package::wanted()
    }

    /// The fonts the design names, for the host to lend those it has: each family in the weights and slants
    /// its text is set in, and every face of the families of the selected text, whose styles the editor lists.
    pub(crate) fn fonts_named(&self) -> Vec<FontUse> {
        let Ok(ds) = self.ds() else { return Vec::new() };
        let of_design = {
            let (known, uses) = &*self.fonts_named.borrow();
            known.upgrade().is_some_and(|known| Arc::ptr_eq(&known, &ds.doc)).then(|| uses.clone())
        };
        let mut uses = of_design.unwrap_or_else(|| {
            let named = kition_mockup_engine::fonts::named(&ds.doc).into_iter();
            let uses: Vec<FontUse> =
                named.map(|(font_family, weight, italic)| FontUse { font_family, weight: Some(weight), italic: Some(italic) }).collect();
            *self.fonts_named.borrow_mut() = (Arc::downgrade(&ds.doc), uses.clone());
            uses
        });
        uses.extend(whole(kition_mockup_engine::fonts::families_of(&ds.doc, &ds.selection).iter().map(String::as_str)));
        uses
    }

    /// The fonts the text of `command` waits for before it runs and measures it: those the host lends, and
    /// the kit's own that are still to come.
    pub(crate) fn fonts_for_command(&self, command: &str, params: &Value) -> Vec<FontUse> {
        let of_kit = Self::want_command_fonts(command, params).into_iter().map(FontUse::family);
        let mut named = Vec::new();
        families(params, &mut named);
        let lent = if command == "text.preview" {
            // Tried on as the pointer passes over the list.
            let usual = |font: FontUse| FontUse { weight: Some(400), italic: Some(false), ..font };
            whole(named).into_iter().map(usual).collect()
        } else if sets_a_style(command, params)
            && let Ok(ds) = self.ds()
        {
            let of_design = kition_mockup_engine::fonts::named(&ds.doc);
            whole(named.into_iter().chain(of_design.iter().map(|(family, ..)| family.as_str())))
        } else {
            whole(named)
        };
        of_kit.chain(lent).collect()
    }

    /// Fonts came: the texts whose box was measured in a stand-in while theirs was on its way are measured
    /// again, as the kit's own change: no step of anyone's undo, and a saved design stays saved.
    pub(crate) fn measure_again(&mut self) {
        let ids = self.ds().map(|ds| kition_mockup_engine::fonts::measured_without(&ds.doc)).unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        let saved = !self.dirty();
        let ids: Vec<u64> = ids.into_iter().map(|id| id.0).collect();
        // Refused in a design that is only read: it is drawn in the font, in the box it has.
        if self.execute_as("text.refit", json!({ "ids": ids }), &Origin::system("fonts")).is_ok()
            && saved
            && let Ok(ds) = self.session.ds_mut()
        {
            ds.saved_as_committed();
        }
    }

    /// Asks for the files the text of `command` needs, before it runs and measures it; answers their
    /// families, so the command waits for them.
    fn want_command_fonts(command: &str, params: &Value) -> Vec<&'static str> {
        if !package::awaits() {
            return Vec::new();
        }
        if brings_hidden_text(command, params) {
            return package::want_all();
        }
        let given = |key: &str| params.get(key).and_then(Value::as_str);
        if matches!(command, "file.open" | "file.import") {
            let data = given("data").unwrap_or_default();
            let data = data.split_once(',').map_or(data, |(_, data)| data);
            return want_for_file(given("name").unwrap_or_default(), &STANDARD.decode(data.trim()).unwrap_or_default());
        }
        let mut found = Vec::new();
        strings(params, &mut found);
        let mut families = package::want_for(found);
        if command == "command.batch" {
            for step in params.get("commands").and_then(Value::as_array).into_iter().flatten() {
                if let (Some(command), Some(params)) = (step.get("command").and_then(Value::as_str), step.get("params")) {
                    let more = Self::want_command_fonts(command, params);
                    families.extend(more.into_iter().filter(|family| !families.contains(family)).collect::<Vec<_>>());
                }
            }
        }
        families
    }
}
