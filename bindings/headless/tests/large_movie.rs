//! `mockup_export` of a movie longer than one message of the Kit Process Protocol (64 MiB, 48 MB of a
//! file in base64), through the kits' MCP server's tools and the `kition-mockup` executable: the answer
//! comes in parts (the feature `answer.parts`), and the file is a whole movie. The host skipped such an
//! answer, and the export never ended (case `regressions/issue-large-movie-in-one-message`).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::path::PathBuf;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use kition_kit::KitDocument;
use kition_kits::control::Limits;
use kition_kits::tools::{self, CallOptions};
use kition_kits::{KitDefinition, KitManager};
use kition_mockup_kit::MockupDocument;
use serde_json::json;

const MANIFEST: &str = include_str!("../../../kit.json");
/// In base64 this is more than a message holds.
const MORE_THAN_A_MESSAGE: usize = 48 << 20;
/// Screens enough for one the movie has not shown yet in each of its 14 pictures: one goes on to the next
/// after 30 ms, and a picture lasts 40.
const SCREENS: u64 = 20;

/// A picture of `side` x `side` points in black, white and the six colours between, in no order: what a
/// movie holds least well.
fn noise(side: u32, seed: u64) -> Vec<u8> {
    let mut state = 0x9e37_79b9_7f4a_7c15_u64 ^ seed.wrapping_mul(0x2545_f491_4f6c_dd1d);
    let picture = image::RgbImage::from_fn(side, side, |_, _| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        image::Rgb([0, 1, 2].map(|bit| if state >> (40 + bit) & 1 == 1 { 255 } else { 0 }))
    });
    let mut png = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

/// A prototype whose screens, each of a noise of its own, follow one another by themselves.
fn prototype() -> Vec<u8> {
    let mut doc = MockupDocument::create("Noise.kmockup", 1920, 2180).unwrap();
    let mut screens = vec![doc.query("layers", &json!({})).unwrap()["rows"][0]["id"].clone()];
    for screen in 1..SCREENS {
        let made = doc.execute("frame.add", json!({ "x": screen * 2000, "y": 0, "width": 1920, "height": 2180 })).unwrap();
        screens.push(made["id"].clone());
    }
    for (screen, seed) in screens.iter().zip(1..) {
        let picture = json!({ "target": screen, "data": STANDARD.encode(noise(256, seed)), "mode": "tile" });
        doc.execute("image.place", picture).unwrap();
    }
    for pair in screens.windows(2) {
        let next = json!({
            "id": pair[0], "trigger": { "kind": "afterDelay", "delay": 30 }, "action": { "kind": "navigate", "dest": pair[1] },
            "transition": { "kind": "instant" }
        });
        doc.execute("proto.interaction.add", next).unwrap();
    }
    // With its pictures, as the executable saves a design.
    kition_mockup_format::package_every_file(true);
    doc.save(None).unwrap()
}

/// The names of the boxes an MP4 file consists of; `None` when the last one does not end with the file.
fn boxes(movie: &[u8]) -> Option<Vec<String>> {
    let (mut at, mut names) = (0, Vec::new());
    while at < movie.len() {
        let size = u32::from_be_bytes(movie.get(at..at + 4)?.try_into().ok()?);
        names.push(String::from_utf8_lossy(movie.get(at + 4..at + 8)?).into_owned());
        at += usize::try_from(size).ok().filter(|size| *size >= 8)?;
    }
    (at == movie.len()).then_some(names)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_movie_larger_than_a_message_arrives_whole() {
    let kit = KitDefinition::from_manifest_text(MANIFEST).unwrap();
    let dir = std::env::temp_dir().join(format!("kition-mockup-large-movie-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = std::fs::canonicalize(dir).unwrap();
    std::fs::write(dir.join("Noise.kmockup"), prototype()).unwrap();
    let program = PathBuf::from(env!("CARGO_BIN_EXE_kition-mockup"));
    // How long a build without optimization takes to make the movie is not what is asked here.
    let limits = Limits { call_timeout: Duration::from_secs(900), ..Limits::default() };
    let kits = KitManager::new(Some(dir.clone()), vec![(kit, Some(program))]).with_limits(limits).unwrap();

    let input = json!({ "path": "Noise.kmockup", "to": "Noise.mp4", "options": { "duration": 560, "fps": 25 } });
    let answer = match tools::call_as(&kits, "mockup_export", &input, CallOptions::default(), "agent-me").await {
        Some(Ok(output)) => output.output,
        Some(Err(error)) => panic!("mockup_export: {}", error.structured()),
        None => panic!("mockup_export is no tool"),
    };
    let movie = std::fs::read(dir.join("Noise.mp4")).unwrap();
    assert!(movie.len() > MORE_THAN_A_MESSAGE, "{} bytes are one message", movie.len());
    assert_eq!(answer["bytes"], json!(movie.len()), "{answer}");
    let boxes = boxes(&movie).unwrap();
    for name in ["ftyp", "moov", "mdat"] {
        assert!(boxes.iter().any(|found| found == name), "{name} is in {boxes:?}");
    }

    kits.shutdown().await;
    let _ = std::fs::remove_dir_all(&dir);
}
