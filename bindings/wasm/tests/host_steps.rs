//! A host's steps through the tools (`origin: "system"`) are in the form `design_commands` lists, as
//! an agent's are, on a closed design and on an open one (agent-interface R16), and the design is
//! summed up by what is in it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use kition_design_kit::DesignDocument;
use kition_kit::KitDocument;
use kition_kit::dispatch::{Role, in_published_form};
use kition_kit::kdm::Origin;
use kition_kit::testing::check_host_steps;
use serde_json::{Value, json};

fn design() -> DesignDocument {
    DesignDocument::create("Card.kdesign", 400, 300).unwrap()
}

/// The design's page, as an agent reads it.
fn page(doc: &DesignDocument) -> Value {
    doc.agent_inspect().unwrap()["pages"][0]["id"].clone()
}

/// Runs `step`; `page:…` stands for the design's page, as in the guide.
fn step(doc: &mut DesignDocument, step: &Value, origin: &Origin) -> Result<Value, String> {
    let mut params = step["params"].clone();
    if params["parent"] == "page:…" {
        params["parent"] = page(doc);
    }
    doc.execute_as(step["command"].as_str().unwrap(), params, origin)
}

/// The steps of the guide's `design_run`.
fn guide() -> Value {
    let guide = include_str!("../../../agent/guide.md");
    let run = guide.split("design_run ").nth(1).unwrap();
    serde_json::Deserializer::from_str(run).into_iter::<Value>().next().unwrap().unwrap()["steps"].clone()
}

// regressions/issue-host-steps-refused
#[test]
fn a_hosts_steps_run_as_an_agents_do() {
    let doc = check_host_steps(&guide(), design, step).unwrap();
    assert_eq!(doc.summary(), "1 page, 4 layers");
}

// regressions/issue-host-steps-refused
#[test]
fn a_hosts_comment_names_layers_as_an_agents_does() {
    let steps = json!([
        { "command": "node.add", "as": "box", "params": { "kind": "rectangle", "parent": "page:…", "frame": { "x": 0, "y": 0, "width": 40, "height": 20 } } },
        { "command": "comment.add", "as": "asked", "params": { "anchor": { "ids": ["$box"] }, "body": "Wider?" } },
        { "command": "comment.reply", "params": { "id": "$asked", "body": "Yes." } },
        { "command": "comment.list", "params": {} },
    ]);
    check_host_steps(&steps, design, step).unwrap();
}

/// How many steps `scope` has to undo and to redo.
fn steps(doc: &DesignDocument, scope: &str) -> (usize, usize) {
    let read = doc.query("history", &json!({ "scope": scope })).unwrap();
    let count = |list: &str| read[list].as_array().unwrap().len();
    (count("undo"), count("redo"))
}

// regressions/issue-host-change-in-person-undo
#[test]
fn a_hosts_change_is_in_no_undo_history() {
    let (agent, host) = (Origin::agent("a1"), Origin::system("host"));
    let mut doc = design();
    let parent = page(&doc);
    let square = |x: u32| json!({ "kind": "rectangle", "parent": parent, "frame": { "x": x, "y": 10, "width": 20, "height": 20 } });
    let layers = |doc: &DesignDocument| doc.inspect().unwrap()["layers"].as_u64().unwrap();
    doc.execute_as("node.add", square(0), &agent).unwrap();
    doc.execute("shape.rectangle", json!({ "x": 100, "y": 10, "width": 20, "height": 20 })).unwrap();
    let (person, agents, before) = (steps(&doc, "person"), steps(&doc, "agent"), layers(&doc));
    let version = doc.version().unwrap();

    // A host's step comes through the tools, in the form they list.
    let by_host = |doc: &mut DesignDocument, params: Value| in_published_form(Role::System, || doc.execute_as("node.add", params, &host)).unwrap();
    let made = by_host(&mut doc, square(200))["id"].clone();
    assert_eq!(layers(&doc), before + 1, "the host's change is made");
    assert!(doc.version().unwrap() != version, "and goes to the others in the design");
    assert_eq!(steps(&doc, "person"), person, "no step in the person's history");
    assert_eq!(steps(&doc, "agent"), agents, "nor in the agents'");

    let held = |doc: &DesignDocument, id: &Value| {
        let id: u64 = id.as_str().unwrap().rsplit(':').next().unwrap().parse().unwrap();
        doc.query("node", &json!({ "id": id })).is_ok()
    };
    assert!(doc.undo().unwrap().0);
    assert_eq!(layers(&doc), before, "the person's Undo takes back the person's own step");
    assert!(held(&doc, &made), "and keeps the host's change");

    // A host's change keeps what the person can do again.
    by_host(&mut doc, square(300));
    assert_eq!(steps(&doc, "person").1, 1);
    assert!(doc.redo().unwrap().0);
    assert_eq!(layers(&doc), before + 2);
    doc.execute_as("edit.undo", json!({}), &agent).unwrap();
    assert_eq!(layers(&doc), before + 1, "an agent's Undo takes back the agent's own step");
    assert!(held(&doc, &made));
}

// regressions/issue-summary-is-a-size
#[test]
fn a_design_is_summed_up_by_what_is_in_it() {
    // A new design holds the frame of the size it was made with.
    let mut doc = design();
    assert_eq!(doc.summary(), "1 page, 1 layer");
    let rectangle = json!({ "kind": "rectangle", "parent": page(&doc), "frame": { "x": 0, "y": 0, "width": 40, "height": 20 } });
    doc.execute_as("node.add", rectangle.clone(), &Origin::agent("a1")).unwrap();
    assert_eq!(doc.summary(), "1 page, 2 layers");
    doc.execute_as("node.add", rectangle, &Origin::agent("a1")).unwrap();
    assert_eq!(doc.summary(), "1 page, 3 layers");
}
