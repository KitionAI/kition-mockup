//! The comment commands as an agent runs them. The seven every kit has are kition-sdk's one form
//! (KitCommon CM-C2a, `kition_kit::comments::commands`): the same ids, parameters and answers.
//! What only a design has is beside them: the threads of one page, where a thread's pin is on its
//! page now, whether it has a comment the agent has not marked read, a comment's reactions and when
//! it was edited; and four commands more (`comment.react`, `comment.markRead`, `comment.link`,
//! `comment.people`).
//!
//! The person's editor calls the engine in another form (the selection for an anchor, a comment by
//! its thread's `id` and its own `comment`, the current page's threads, filtered and sorted), so an
//! agent's call is turned into the engine's here ([`params`]) and its answer back ([`answer`]);
//! `comment.list` is answered here ([`list`]).

use std::collections::HashMap;
use std::sync::OnceLock;

use kition_kit::KitCommand;
use kition_kit::comments::{self, Anchors, WRITES};
use kition_kit::kdm::Tx;
use kition_kit::kdm::comment::CommentAnchor;
use kition_kit::session::KitError;
use kition_mockup_doc::{Comment, Document};
use kition_mockup_engine::cmd::comment as engine;
use serde_json::{Map, Value, json};

use super::ids::{self, COMMENT, Names, PAGE, THREAD};

/// The one form of a thread's place, as a refusal says it.
const PLACE: &str = "{page: \"page:…\", point: {x, y}} on a page, or {ids: [\"shape:…\"], point?: {x, y}, quote?} on a layer (`quote` the words of a text layer it is about)";

/// The parameters that are the host's own person's to give (KitCommon CM-C5).
const PERSONS: [&str; 3] = ["author", "name", "created"];

/// A design's anchor, for the shared commands' schemas.
struct MockupAnchors;

impl Anchors for MockupAnchors {
    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "x-khp-type": "kdm.CommentAnchor",
            "description": "Where the thread is: {page: \"page:…\", point: {x, y}} on a page, or {ids: [\"shape:…\"], point: {x, y}} on a layer, in px; on words of a text layer, {ids, quote}.",
            "properties": {
                "page": { "type": "string", "description": "A page's id, `page:…`." },
                "ids": { "type": "array", "items": { "type": "string" }, "description": "The layer it is on, `[\"shape:…\"]`: one." },
                "quote": { "type": "string", "description": "The words of the layer's text the thread is about." },
                "point": {
                    "type": "object",
                    "additionalProperties": false,
                    "description": "The pin: from the layer's top left corner with `ids` (its top right corner when left out), else on the page.",
                    "properties": { "x": { "type": "number", "unit": "px" }, "y": { "type": "number", "unit": "px" } }
                }
            }
        })
    }

    fn notation(&self) -> String {
        "{ page: string, point: { x, y } } | { ids: string[], point?: { x, y }, quote?: string }".to_owned()
    }

    /// The engine places its threads itself ([`place`]).
    fn check(&self, _tx: &Tx<'_>, _value: &Value) -> kition_kit::session::Result<CommentAnchor> {
        Err(KitError::new("invalid-params: a design's comments are the engine's"))
    }
}

/// The seven shared commands as a design offers them.
fn shared() -> &'static HashMap<String, KitCommand> {
    static SHARED: OnceLock<HashMap<String, KitCommand>> = OnceLock::new();
    SHARED.get_or_init(|| {
        let mut commands = comments::commands(&MockupAnchors);
        for command in &mut commands {
            let Some(Value::Object(schema)) = command.schema.as_mut() else { continue };
            // The engine writes the time itself.
            schema.remove("created");
            if command.id == "comment.list" {
                schema.insert("page".into(), json!({ "type": "string", "description": "A page's id, `page:…`: only the threads on it." }));
                command.params = Some("{ page?: string, resolved?: boolean, author?: string }".to_owned());
                if let Some(answer) = command.output_schema.as_mut() {
                    own_members(answer);
                }
            } else if let Some(notation) = command.params.as_mut() {
                *notation = notation.replace(", created?: string", "");
            }
        }
        commands.into_iter().map(|command| (command.id.clone(), command)).collect()
    })
}

/// Adds what a design's threads and comments have beside the shared members to `comment.list`'s
/// answer.
fn own_members(answer: &mut Value) {
    let mut add = |at: &str, members: Value| {
        if let (Some(Value::Object(known)), Value::Object(members)) = (answer.pointer_mut(at), members) {
            known.extend(members);
        }
    };
    add(
        "/properties/threads/items/properties",
        json!({
            "x": { "type": "number", "unit": "px", "required": true, "description": "Where its pin is on its page now" },
            "y": { "type": "number", "unit": "px", "required": true },
            "unread": { "type": "boolean", "required": true, "description": "Whether it has a comment you have not marked read (comment.markRead)" },
        }),
    );
    add(
        "/properties/threads/items/properties/comments/items/properties",
        json!({
            "edited": { "type": "string", "description": "When its text was last changed, ISO 8601 UTC" },
            "reactions": { "type": "array", "required": true, "description": "The emoji on it, each with who left it", "items": { "type": "object", "additionalProperties": false, "properties": {
                "emoji": { "type": "string", "required": true },
                "users": { "type": "array", "required": true, "items": { "type": "string" } },
            } } },
        }),
    );
}

/// The parameters of a comment command only a design has.
fn own_schema(command: &str) -> Option<Map<String, Value>> {
    let thread = json!({ "type": "string", "description": "A thread's id, `thread:…`, as comment.list reads it.", "required": true });
    let comment = json!({ "type": "string", "description": "A comment's id, `comment:…` (a thread's first comment or a reply), as comment.list reads it.", "required": true });
    let members: Vec<(&str, Value)> = match command {
        "comment.react" => vec![("id", comment), ("emoji", json!({ "type": "string", "required": true })), ("on", json!({ "type": "boolean" }))],
        "comment.markRead" => {
            vec![
                ("id", json!({ "type": "string", "description": "A thread's id, `thread:…`; left out: every thread." })),
                ("read", json!({ "type": "boolean" })),
            ]
        }
        "comment.link" => vec![("id", thread)],
        "comment.people" => vec![("author", json!({ "type": "string", "description": "Who is asking." }))],
        _ => return None,
    };
    Some(members.into_iter().map(|(member, node)| (member.to_owned(), node)).collect())
}

/// Lists `command` as an agent writes it; answers whether it is one of these.
pub(crate) fn declare(command: &mut KitCommand) -> bool {
    if !super::PASSED.contains(&command.id.as_str()) {
        return false;
    }
    if let Some(shared) = shared().get(&command.id) {
        command.description.clone_from(&shared.description);
        command.params.clone_from(&shared.params);
        command.schema.clone_from(&shared.schema);
        command.output_schema.clone_from(&shared.output_schema);
        return true;
    }
    let Some(schema) = own_schema(&command.id) else { return false };
    command.schema = Some(Value::Object(schema));
    true
}

/// Refuses a parameter `command` does not take: a person's own first (KitCommon CM-C5), whatever
/// its value.
pub(crate) fn refuse(command: &str, given: &Map<String, Value>) -> Result<(), String> {
    let writes = WRITES.contains(&command);
    if let Some(key) = PERSONS.into_iter().find(|key| writes && given.contains_key(*key)) {
        return Err(format!("invalid-params: `{key}` is not yours to give, whatever its value: leave it out, a comment is written as you, now"));
    }
    let own = own_schema(command);
    let schema = own.as_ref().or_else(|| shared().get(command)?.schema.as_ref()?.as_object());
    let Some(schema) = schema else { return Ok(()) };
    let takes: Vec<&str> = schema.keys().map(String::as_str).filter(|key| !writes || !PERSONS.contains(key)).collect();
    match given.keys().find(|key| !takes.contains(&key.as_str())) {
        None => Ok(()),
        Some(unknown) => Err(format!("invalid-params: {command} takes no `{unknown}`: it takes {}", takes.join(", "))),
    }
}

/// An agent's parameters of a comment command as the engine takes them: an `id` the thread's
/// number, with `comment` beside it when it names one comment; an anchor's page and layer their
/// numbers. Refused with the one form otherwise.
pub(crate) fn params(doc: &Document, command: &str, mut out: Map<String, Value>) -> Result<Value, String> {
    if matches!(command, "comment.add" | "comment.move") {
        let anchor = place(doc, command, out.get("anchor"))?;
        out.insert("anchor".into(), anchor);
    }
    let needs_id = !matches!(command, "comment.add" | "comment.list" | "comment.markRead" | "comment.people");
    let id = out.get("id").filter(|id| !id.is_null()).cloned();
    let Some(id) = id else {
        if needs_id {
            return Err(format!("invalid-params: {command} needs `id`, {}", named(command)));
        }
        return Ok(Value::Object(out));
    };
    let one = match command {
        "comment.edit" | "comment.react" => true,
        "comment.delete" => match id.as_str() {
            Some(text) if text.starts_with(COMMENT) => true,
            Some(text) if text.starts_with(THREAD) => false,
            _ => return Err(format!("invalid-params: `id` is {id}: it is {}", named(command))),
        },
        _ => false,
    };
    if one {
        let message = ids::comment_id(&id, "id")?;
        let (thread, key) =
            thread_of_message(doc, message).ok_or_else(|| format!("not-found: the design has no comment {id}; comment.list lists them"))?;
        out.insert("id".into(), Value::from(thread));
        out.insert("comment".into(), Value::from(key));
    } else {
        let thread = ids::thread_id(&id, "id")?;
        if doc.comment(thread).is_none() {
            return Err(format!("not-found: the design has no comment thread {id}; comment.list lists them"));
        }
        out.insert("id".into(), Value::from(thread));
    }
    Ok(Value::Object(out))
}

/// What the `id` of `command` is.
fn named(command: &str) -> &'static str {
    match command {
        "comment.edit" | "comment.react" => "a comment's id, \"comment:<n>\", as comment.list reads it",
        "comment.delete" => {
            "a comment's id, \"comment:<n>\", to delete that one, or a thread's, \"thread:<n>\", to delete it whole, as comment.list reads them"
        }
        _ => "a comment thread's id, \"thread:<n>\", as comment.list reads it",
    }
}

/// The thread holding message `message`, and what the engine calls the message in it.
fn thread_of_message(doc: &Document, message: u64) -> Option<(u64, String)> {
    doc.comments.iter().find_map(|thread| {
        let held = |m: &kition_mockup_doc::Message| m.id == message || (m.id == 0 && thread.id == message);
        thread.messages().enumerate().find(|(_, m)| held(m)).map(|(index, m)| (thread.id, engine::comment_id(m, index)))
    })
}

/// The engine's anchor of the place an agent names: a point of a page, or a layer. The person's
/// selection and page are never used.
fn place(doc: &Document, command: &str, anchor: Option<&Value>) -> Result<Value, String> {
    let missing = || format!("invalid-params: {command} needs `anchor`, the place of the thread: {PLACE}. The selection is not used");
    let given = |key: &str| anchor.and_then(|anchor| anchor.get(key)).filter(|value| !value.is_null());
    let mut out: Map<String, Value> = match anchor {
        Some(Value::Object(members)) if members.values().any(|value| !value.is_null()) => {
            members.iter().filter(|(_, value)| !value.is_null()).map(|(key, value)| (key.clone(), value.clone())).collect()
        }
        None | Some(Value::Null | Value::Object(_)) => return Err(missing()),
        Some(other) => return Err(format!("invalid-params: `anchor` is {other}: it is {PLACE}")),
    };
    let page = given("page").map(|page| ids::engine_id(doc, page, "anchor.page", Names::Page)).transpose()?;
    if let Some(page) = page {
        out.insert("page".into(), Value::String(page.0.to_string()));
    }
    let Some(layers) = given("ids") else {
        if page.is_none() || given("point").is_none() {
            return Err(missing());
        }
        return Ok(Value::Object(out));
    };
    let layers = ids::engine_ids(doc, layers, "anchor.ids", Names::Layer)?;
    let [layer] = layers.as_slice() else {
        return Err(format!("invalid-params: `anchor.ids` names {} layers: a thread is on one, {PLACE}", layers.len()));
    };
    let on = doc.page_of(*layer).filter(|page| doc.pages.contains(page));
    if on.is_none() || page.is_some_and(|page| on != Some(page)) {
        let (layer, page) = (ids::typed(doc, *layer), page.map_or_else(|| "a page".to_owned(), |page| ids::typed(doc, page)));
        return Err(format!("invalid-params: `anchor.ids` names {layer}, which is not on {page}: give {PLACE}"));
    }
    out.insert("ids".into(), json!([layer.0.to_string()]));
    Ok(Value::Object(out))
}

/// The engine's answer to an agent's write: a new thread's or comment's id, `{}` for the others of
/// the seven; the answers of a design's own commands as they are.
pub(crate) fn answer(command: &str, answer: Value) -> Value {
    let number = |key: &str| answer.get(key).and_then(|id| id.as_u64().or_else(|| id.as_str()?.parse().ok()));
    let made = |prefix: &str, id: Option<u64>| id.map(|id| json!({ "id": format!("{prefix}{id}") }));
    match command {
        "comment.add" => made(THREAD, number("id")).unwrap_or(answer),
        "comment.reply" => made(COMMENT, number("comment")).unwrap_or(answer),
        command if WRITES.contains(&command) => json!({}),
        _ => answer,
    }
}

/// `comment.list` for an agent, `reader` the principal it writes as: every thread of the design, in
/// the order they were started, or those the filters keep: on `page`, `resolved` or open, with a
/// comment by `author`.
pub(crate) fn list(doc: &Document, params: &Value, reader: &str) -> Result<Value, String> {
    if let Some(given) = params.as_object() {
        refuse("comment.list", given)?;
    }
    let given = |key: &str| params.get(key).filter(|value| !value.is_null());
    let page = given("page").map(|page| ids::engine_id(doc, page, "page", Names::Page)).transpose()?;
    let resolved = match given("resolved") {
        None => None,
        Some(Value::Bool(flag)) => Some(*flag),
        Some(other) => return Err(format!("invalid-params: `resolved` is {other}: true for resolved threads, false for open ones")),
    };
    let author = match given("author") {
        None => None,
        Some(Value::String(author)) => Some(author.as_str()),
        Some(other) => return Err(format!("invalid-params: `author` is {other}: the id of who wrote a comment, as comment.list reads it")),
    };
    let threads: Vec<Value> = (doc.comments.iter())
        .filter(|c| page.is_none_or(|page| c.page == page))
        .filter(|c| resolved.is_none_or(|wanted| c.resolved == wanted))
        .filter(|c| author.is_none_or(|author| c.messages().any(|m| m.author == author)))
        .map(|c| thread(doc, c, reader))
        .collect();
    Ok(json!({ "threads": threads }))
}

/// One thread as `comment.list` reads it. One whose layer or page was deleted is `orphaned`, with
/// the name of the place it was on.
fn thread(doc: &Document, c: &Comment, reader: &str) -> Value {
    let mut read = engine::comment_json(doc, c, reader);
    let lost = c.orphaned.is_some() || !doc.pages.contains(&c.page) || c.anchor.is_some_and(|layer| !doc.contains(layer));
    let mut anchor = json!({ "page": format!("{PAGE}{}", c.page.0), "point": { "x": c.x, "y": c.y } });
    if let Some(layer) = c.anchor {
        anchor["ids"] = json!([ids::typed(doc, layer)]);
    }
    if !c.quote.is_empty() {
        anchor["quote"] = json!(c.quote);
    }
    let label = c.orphaned.clone().filter(|label| !label.is_empty()).map_or_else(|| read["anchor"]["label"].take(), Value::String);
    if !label.is_null() {
        anchor["label"] = label;
    }
    let comments: Vec<Value> = read["comments"]
        .take()
        .as_array_mut()
        .map(std::mem::take)
        .unwrap_or_default()
        .into_iter()
        .zip(c.messages().enumerate())
        .map(|(mut read, (index, m))| {
            // The first message's id is the thread's when it has none of its own (a file's).
            let id = if m.id == 0 && index == 0 { c.id } else { m.id };
            if id != 0 {
                read["id"] = json!(format!("{COMMENT}{id}"));
            }
            if m.created == 0
                && let Some(members) = read.as_object_mut()
            {
                members.remove("created");
            }
            read
        })
        .collect();
    let mut out = json!({
        "id": format!("{THREAD}{}", c.id), "anchor": anchor, "resolved": c.resolved, "comments": comments,
        "x": read["x"], "y": read["y"], "unread": read["unread"],
    });
    if lost {
        out["orphaned"] = json!(true);
    }
    out
}
