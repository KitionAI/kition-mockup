//! A design undone back to what its file holds has no unsaved changes (engine contract E4), whoever undid
//! which step, so a failed agent call that is taken back leaves the agent's earlier, saved call to undo
//! (KHP A53).
#![allow(clippy::unwrap_used)]

use kition_design_kit::DesignDocument;
use kition_kit::KitDocument;
use kition_kit::kdm::Origin;
use serde_json::{Value, json};

fn agent() -> Origin {
    Origin::agent("agent:drafter")
}

fn design() -> DesignDocument {
    DesignDocument::create("Card.kdesign", 400, 300).unwrap()
}

/// The person's rectangle.
fn square(doc: &mut DesignDocument, x: f64) {
    doc.execute("shape.rectangle", json!({ "x": x, "y": 10, "width": 20, "height": 20 })).unwrap();
}

/// A rectangle of the agent's.
fn agents_square(doc: &mut DesignDocument, x: f64) {
    let page = doc.agent_inspect().unwrap()["pages"][0]["id"].clone();
    let params = json!({ "kind": "rectangle", "parent": page, "frame": { "x": x, "y": 10, "width": 20, "height": 20 } });
    doc.execute_as("node.add", params, &agent()).unwrap();
}

fn agents(doc: &mut DesignDocument, command: &str) {
    let answer: Value = doc.execute_as(command, json!({ "scope": "agent" }), &agent()).unwrap();
    assert_eq!(answer["done"], true, "{command}");
}

fn save(doc: &mut DesignDocument) {
    doc.save(None).unwrap();
    doc.mark_saved();
}

// regressions/issue-failed-run-undo
#[test]
fn an_undo_back_to_the_save_leaves_nothing_unsaved() {
    let mut doc = design();
    agents_square(&mut doc, 5.0);
    // A save whose write failed is none.
    doc.save(None).unwrap();
    doc.save_dropped();
    assert!(doc.dirty());
    save(&mut doc);
    assert!(!doc.dirty());

    // A second step that is taken back, as a failed run is: the first is still the agent's to undo.
    agents_square(&mut doc, 45.0);
    assert!(doc.dirty());
    agents(&mut doc, "edit.undo");
    assert!(!doc.dirty(), "the design is what its file holds");
    agents(&mut doc, "edit.undo");
    assert!(doc.dirty(), "the file holds the rectangle that is undone");
    agents(&mut doc, "edit.redo");
    assert!(!doc.dirty());
}

/// Undone in another order than they were made: the design is another copy of the saved one.
#[test]
fn the_persons_step_and_then_the_agents_undone_leave_nothing_unsaved() {
    let mut doc = design();
    square(&mut doc, 5.0);
    save(&mut doc);
    square(&mut doc, 45.0);
    agents_square(&mut doc, 85.0);
    assert!(doc.undo().unwrap().0);
    assert!(doc.dirty(), "the agent's rectangle is not in the file");
    agents(&mut doc, "edit.undo");
    assert!(!doc.dirty());
    assert!(doc.redo().unwrap().0);
    assert!(doc.dirty());
}

/// While a save is under way the file may hold either state: an undo back to the older one is unsaved,
/// and once the write has failed the file holds that one.
#[test]
fn an_undo_while_the_host_writes_the_file_is_unsaved() {
    let mut doc = design();
    square(&mut doc, 5.0);
    save(&mut doc);
    square(&mut doc, 45.0);
    doc.save(None).unwrap();
    assert!(doc.undo().unwrap().0);
    assert!(doc.dirty(), "the bytes under way hold both rectangles");
    doc.mark_saved();
    assert!(doc.dirty(), "the file holds both rectangles");
    assert!(doc.redo().unwrap().0);
    assert!(!doc.dirty());
}
