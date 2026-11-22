//! ReplayMod for Horizon: exact 1:1 Rust port of ReplayMod (GPL-3.0-or-later,
//! https://github.com/ReplayMod/replaymod) and of the ReplayStudio pieces it
//! builds on (LGPL-3.0-or-later, https://github.com/ReplayMod/ReplayStudio).
//! Every module carries the licence of the upstream file it ports; this
//! combined work is distributed as GPL-3.0-or-later.
//!
//! The ported surface: the ReplayStudio timeline model, changes, serialization
//! and zip container (`changes`, `mcpr`, `pathing`, `serialize`, `replayfile`,
//! `zipfile`, `zipio`), and ReplayMod's sender/processing/sync, preview,
//! sptimeline, camera, playback and recording layers. The game-facing side
//! (capturing packets into a recording, driving a live camera from a playback,
//! rendering the path preview) needs API surfaces Horizon's mod API 0.2 does
//! not expose yet; those are listed as gaps in `horizon-mod.toml` and on the
//! linked horizon issues.

pub mod runtime;
pub use runtime::{
    camera, changes, mcpr, pathing, playback, player, preview, processing, recording, replayfile,
    sender, serialize, sptimeline, sync, zipio, zipfile,
};

/// The mod.
#[derive(Default)]
pub struct ReplayMod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ReplayMod {
    /// Upstream ReplayMod registers its settings (recording options, camera
    /// smoothing), the replay GUI screens and its packet/camera integration.
    /// None of those surfaces exist on mod API 0.2 yet: there is no packet
    /// interception for the recorder and the sender, no camera-entity control
    /// for playback, and no render hook for the path preview. Until they land,
    /// `register` declares nothing; the ported algorithms above are exercised
    /// by the crate's tests against the pinned SDK revisions.
    fn register(&self, _registrar: &mut dyn mod_api::Registrar, _cx: &mod_api::RegistrationContext) {
    }
}
