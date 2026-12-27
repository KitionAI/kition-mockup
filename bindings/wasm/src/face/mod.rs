//! What an agent sees of the kit, and nothing else (the agent interface standard, kition-sdk
//! `docs/standards/agent-interface.md`): one id for each object ([`ids`]) in every parameter,
//! answer, read and diagnostic. The engine and the person's editor keep their own numbers and
//! words; an agent's call is turned into the engine's here, and the engine's answer back.

use kition_design_doc::{Document, NodeId};
use serde_json::{Map, Value};

pub(crate) mod comments;
pub(crate) mod fixes;
pub(crate) mod hooks;
pub(crate) mod ids;
pub(crate) mod kept;
pub(crate) mod props;

use ids::Names;

/// The commands an agent runs as the engine has them, ids aside ([`engine_params`]): the comments,
/// undo and redo, the file's properties, and the reads Kition's tools run for it.
pub(crate) const PASSED: &[&str] = &[
    "comment.list",
    "comment.add",
    "comment.reply",
    "comment.edit",
    "comment.resolve",
    "comment.move",
    "comment.delete",
    "comment.react",
    "comment.markRead",
    "comment.link",
    "comment.people",
    "edit.undo",
    "edit.redo",
    "file.properties",
    "file.inspect",
    "file.render",
    "file.export",
];

/// What `kit.json` keeps for the person (`agent.editorOnly`): each command or `command#param` with
/// what an agent uses instead.
pub(crate) fn editor_only() -> &'static Map<String, Value> {
    static TABLE: std::sync::OnceLock<Map<String, Value>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let manifest: Value = serde_json::from_str(include_str!("../../../../kit.json")).unwrap_or(Value::Null);
        manifest.pointer("/agent/editorOnly").and_then(Value::as_object).cloned().unwrap_or_default()
    })
}

/// The editor's state `kit.json` names (`engine.editorState`): the current page, the selection, the
/// view, the edit modes. The headless kit leaves them out of what its agent reads
/// (`kition_kit::document_content`); the open editor's agent reads ([`crate::DesignDocument`]'s
/// `agent_inspect`) leave them out the same way.
pub(crate) fn editor_state() -> &'static [String] {
    static KEYS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    KEYS.get_or_init(|| {
        let manifest: Value = serde_json::from_str(include_str!("../../../../kit.json")).unwrap_or(Value::Null);
        manifest
            .pointer("/engine/editorState")
            .and_then(Value::as_array)
            .map(|keys| keys.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default()
    })
}

/// The refusal of a command or parameter `kit.json` keeps for the person, worded as Kition's
/// tools word it.
pub(crate) fn refuse_editor_only(command: &str, params: &Value) -> Result<(), String> {
    let table = editor_only();
    if let Some(instead) = table.get(command).and_then(Value::as_str) {
        return Err(format!("unknown-command: `{command}` is the editor's, not an agent's command (agent.editorOnly): use {instead}"));
    }
    for key in params.as_object().into_iter().flat_map(|p| p.keys()) {
        if let Some(instead) = table.get(&format!("{command}#{key}")).and_then(Value::as_str) {
            return Err(format!("invalid-params: `{command}` `{key}` is the editor's, not an agent's (agent.editorOnly): use {instead}"));
        }
    }
    Ok(())
}

/// Parameters that always name a layer or a page, at the top of a command's parameters: a number
/// there is refused, an id is turned into the engine's number.
const NAMING: &[(&str, Names)] = &[
    ("ids", Names::Layer),
    ("parent", Names::LayerOrPage),
    ("node", Names::Layer),
    ("component", Names::Layer),
    ("dest", Names::Layer),
    ("layer", Names::Layer),
    ("source", Names::Layer),
];

/// Parameters that name a layer or a page when they hold an id, and are something else otherwise
/// (`"all"`, a word, an index): only an id there is turned into the engine's number.
const MAYBE_NAMING: &[&str] = &["page", "target", "frame", "from", "to", "start", "text", "path"];

/// An agent's parameters for engine command `command`, the ids turned into the engine's numbers.
pub(crate) fn engine_params(doc: &Document, command: &str, params: &Value) -> Result<Value, String> {
    let Some(given) = params.as_object().filter(|_| !crate::agent::owns(command)) else { return Ok(params.clone()) };
    let mut out = given.clone();
    if command.starts_with("comment.") {
        return comments::params(doc, command, out);
    }
    if let Some(id) = given.get("id") {
        let names = if command.starts_with("page.") { Names::Page } else { Names::LayerOrPage };
        out.insert("id".into(), Value::from(ids::engine_id(doc, id, "id", names)?.0));
    }
    for (key, names) in NAMING {
        let Some(value) = given.get(*key).filter(|v| !v.is_null()) else { continue };
        // The tools' own export of the whole page (`agent.export.params`).
        if command == "file.export" && *key == "ids" && value.as_array().is_some_and(Vec::is_empty) {
            continue;
        }
        let converted = match value {
            Value::Array(_) => Value::from(ids::engine_ids(doc, value, key, *names)?.into_iter().map(|id| id.0).collect::<Vec<_>>()),
            one => Value::from(ids::engine_id(doc, one, key, *names)?.0),
        };
        out.insert((*key).to_owned(), converted);
    }
    for key in MAYBE_NAMING {
        if let Some(text) = given.get(*key).and_then(Value::as_str)
            && kition_design_kdm::text_node(text).is_some()
        {
            out.insert((*key).to_owned(), Value::from(ids::engine_id(doc, &Value::String(text.to_owned()), key, Names::LayerOrPage)?.0));
        }
    }
    Ok(Value::Object(out))
}

/// Answer members that hold a layer's or a page's engine number.
const ANSWERED: &[&str] = &["id", "ids", "parent", "page", "pageId", "objectId", "component", "node", "frame", "layers"];

/// The engine's answer to an agent's command, its layers and pages named by their ids. `before`
/// is the design before the call, for the ids of what the call deleted.
pub(crate) fn agent_answer(doc: &Document, before: Option<&Document>, command: &str, answer: Value) -> Value {
    if command.starts_with("comment.") {
        return comments::answer(command, answer);
    }
    let mut answer = answer;
    if let Value::Object(members) = &mut answer {
        for key in ANSWERED {
            if let Some(value) = members.get_mut(*key) {
                type_numbers(doc, before, value);
            }
        }
    }
    answer
}

/// Every whole number in `value` (a number or a list of them) that is a layer or page of `doc` (or
/// of `before`), as its id.
fn type_numbers(doc: &Document, before: Option<&Document>, value: &mut Value) {
    match value {
        Value::Number(number) => {
            if let Some(n) = number.as_u64().map(NodeId)
                && let Some(known) = [Some(doc), before].into_iter().flatten().find(|d| d.contains(n))
            {
                *value = ids::typed_value(known, n);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| type_numbers(doc, before, item)),
        _ => {}
    }
}
