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

/// Another program saves the file while a save is on its way: its answer says that the file holds what that save gave.
#[test]
fn a_save_answered_after_the_file_was_read_again_does_not_take_what_came_since_for_saved() {
    let mut doc = design();
    square(&mut doc, 5.0);
    save(&mut doc);
    let mut theirs = DesignDocument::open("Card.kdesign", &doc.save(None).unwrap()).unwrap();
    square(&mut theirs, 45.0);
    let fresh = DesignDocument::open("Card.kdesign", &theirs.save(None).unwrap()).unwrap();
    assert!(doc.reconcile_reread(&fresh).unwrap());
    square(&mut doc, 85.0);
    doc.mark_saved();
    assert!(doc.dirty(), "the file holds the design without the rectangles that came since");
    save(&mut doc);
    assert!(!doc.dirty());
}

/// A saved design is saved twice more and the host answers the second alone: what another copy put into the file
/// meanwhile, a shape or a library, may yet be written over by the first.
#[test]
fn a_save_the_host_forgot_stays_in_question_when_the_file_is_read_again() {
    for library in [false, true] {
        let mut doc = design();
        square(&mut doc, 5.0);
        doc.execute("component.add", json!({})).unwrap();
        save(&mut doc);
        let mut theirs = DesignDocument::open("Card.kdesign", &doc.save(None).unwrap()).unwrap();
        if library {
            theirs.execute("library.publish", json!({})).unwrap();
        } else {
            square(&mut theirs, 45.0);
        }
        let fresh = DesignDocument::open("Card.kdesign", &theirs.save(None).unwrap()).unwrap();
        doc.save(None).unwrap();
        doc.save_dropped();
        assert!(!doc.dirty(), "both gave what the file holds");
        assert!(doc.reconcile_reread(&fresh).unwrap());
        assert!(doc.dirty(), "library: {library}");
        save(&mut doc);
        assert!(!doc.dirty(), "library: {library}");
    }
}

/// The published library is in the file and not in the KDM state: an undo back to the rest of the file does not save it.
#[test]
fn a_library_published_since_the_save_stays_unsaved() {
    let mut doc = design();
    square(&mut doc, 5.0);
    doc.execute("component.add", json!({})).unwrap();
    save(&mut doc);
    doc.execute("library.publish", json!({})).unwrap();
    square(&mut doc, 45.0);
    assert!(doc.undo().unwrap().0);
    assert!(doc.dirty(), "no file has the library");
    save(&mut doc);
    assert!(!doc.dirty());
}

/// Another copy publishes its library into the file while a save of this one is under way: written after it, that save
/// takes the library out of the file again.
#[test]
fn a_library_a_save_under_way_may_be_written_over_is_not_saved() {
    let mut doc = design();
    square(&mut doc, 5.0);
    doc.execute("component.add", json!({})).unwrap();
    save(&mut doc);
    let mut theirs = DesignDocument::open("Card.kdesign", &doc.save(None).unwrap()).unwrap();
    theirs.execute("library.publish", json!({})).unwrap();
    let fresh = DesignDocument::open("Card.kdesign", &theirs.save(None).unwrap()).unwrap();
    assert!(doc.reconcile_reread(&fresh).unwrap());
    assert!(doc.dirty(), "the bytes given before have no library");
    doc.save(None).unwrap();
    doc.save_dropped();
    assert!(doc.dirty(), "the first save still has no answer");
    save(&mut doc);
    assert!(!doc.dirty());
}
