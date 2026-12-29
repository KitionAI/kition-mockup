//! `kition-mockup`: the Mockup kit for Kition's agent. The same document the in-page editor runs
//! (`kition-mockup-kit`), served headless over the Kit Protocol by `kition-headless`, as the kit's
//! `kit.json` declares it, with the object model (`model.describe`, `model.batch`) over the document's
//! change exchange, and the identity a file carries (`file.identity`, `file.fork`: a
//! `.kmockup` embeds its KDM state, `kition_mockup::MockupFiles`). It never shows a window, and the
//! engine never reads or writes files on the agent's behalf (commands run confined to no folder).
//!
//! It lays out and draws text with Inter, which is compiled in, and with the files the kit brings
//! (`resources.lock.json`), asked of the host once a text needs one, and in the fonts installed on the
//! machine only as the host lends those a design names, as a page does.

use std::process::ExitCode;
use std::sync::Arc;

use kition_headless::{FileIdentity, Headless, KitInfo};

fn main() -> ExitCode {
    kition_mockup_kit::fonts_from_package();
    kition_mockup_kit::serve_agents();
    // No host keeps attachments for this process: what it writes carries its images' bytes.
    kition_mockup_format::package_every_file(true);
    let built = KitInfo::from_manifest(include_str!("../../../kit.json"), kition_mockup_kit::SANDBOXED, kition_mockup_kit::EDITOR_STATE)
        .and_then(|kit| kit.with_resources(include_str!("../../../resources.lock.json")))
        .and_then(|kit| kition_mockup::MockupFiles::new().map(|files| (kit, files)));
    let (kit, files) = match built {
        Ok(built) => built,
        Err(error) => {
            eprintln!("kit: {error}");
            return ExitCode::from(2);
        }
    };
    let backend = Headless::<kition_mockup_kit::MockupDocument>::with_kdm_state_port(kit.clone())
        .with_comment_members()
        .with_file_identity(FileIdentity::Embedded(Arc::new(files)));
    kition_headless::serve_backend(&kit, backend)
}
