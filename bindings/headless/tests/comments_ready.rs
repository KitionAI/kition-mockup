//! The seven comment commands as an agent runs them, in every kit alike (KitCommon CM-C2a), through
//! kition-sdk's shared contract (`kition_headless::comments_ready`) against the backend
//! `kition-design` serves: a thread on a layer, moved to another, and `orphaned` once its layer is
//! gone, its pin where it was on the frame that held it (case `design.comment.threads/agent`).
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::Path;
use std::sync::Arc;

use kition_design_kit::DesignDocument;
use kition_headless::comments_ready::{self, CommentPlace, CommentPlaces, Comments, Orphan, Selection};
use kition_headless::{FileIdentity, Headless, KitInfo};
use kition_kit::comments::CommentMembers;
use serde_json::json;

const MANIFEST: &str = include_str!("../../../kit.json");

/// The rectangle and the ellipse in the frame of `conformance/basic.kdesign`, by the numbers of
/// their ids (`shape:<n>`).
const RECTANGLE: u64 = 5_815_050_711_334_913;
const ELLIPSE: u64 = 5_815_050_711_334_914;

fn kit() -> Headless<DesignDocument> {
    let info = KitInfo::from_manifest(MANIFEST, kition_design_kit::SANDBOXED, kition_design_kit::EDITOR_STATE).unwrap();
    Headless::<DesignDocument>::with_kdm_state_port(info)
        .with_comment_members()
        .with_file_identity(FileIdentity::Embedded(Arc::new(kition_design::DesignFiles::new().unwrap())))
}

fn places() -> CommentPlaces {
    let on = |layer: u64, x: f64| {
        let id = format!("shape:{layer}");
        let point = json!({ "x": x, "y": 10 });
        CommentPlace {
            // The kit fills in the layer's page, and the frame's name.
            listed: json!({ "ids": [id], "page": "page:1", "point": point, "label": "Frame 1" }),
            // The person's editor names layers by the engine's numbers.
            editor: Some(json!({ "ids": [layer.to_string()], "point": point })),
            ..CommentPlace::new(json!({ "ids": [id], "point": point }))
        }
    };
    CommentPlaces {
        anchor: on(RECTANGLE, 12.0),
        elsewhere: on(ELLIPSE, 30.0),
        orphan: Orphan::After(vec![("edit.delete".to_owned(), json!({ "ids": [format!("shape:{RECTANGLE}")] }))]),
    }
}

#[test]
fn an_agents_comments_are_as_in_every_kit() {
    kition_design_kit::serve_agents();
    let repo = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let comments = Comments {
        file: "basic.kdesign",
        places: |_| Ok(places()),
        select: Selection::Ids,
        role: |doc: &mut DesignDocument, role| doc.set_comment_role(role),
        undoes: true,
    };
    if let Err(failures) = comments_ready::check(MANIFEST, repo, kit, comments) {
        panic!("{failures:#?}");
    }
}
