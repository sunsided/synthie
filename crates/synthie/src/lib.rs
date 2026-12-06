//! Core library for the `synth` crate.
//!
//! Exposes DSP modules, core parameter types, and the built-in preset bank.
//! Terminal UI, runtime bootstrap, and filesystem persistence are owned by the
//! binary crate and are not part of this public API.
//!
//! Fuzz harnesses and other non-TUI consumers can import [`audio`] and
//! [`params`] directly without pulling in any terminal dependencies.
//!
//! # Signal flow
//!
//! [`audio::processor::SynthProcessor`] turns [`params::AudioEvent`]s, sent
//! live or produced by a [`audio::sequencer::Sequencer`], into samples:
//!
//! ```mermaid
//! flowchart LR
//!   events[AudioEvent<br/>live or Sequencer] --> channels
//!   events --> drums[DrumMachine]
//!   subgraph channels[N synth channels]
//!     voice[Voice: OSC 1+2, ring mod,<br/>filter, envelopes, LFOs,<br/>arpeggiator, bitcrusher]
//!   end
//!   channels -->|sum, voice normalization| mix((+))
//!   drums --> mix
//!   mix --> chorus[Chorus] --> delay[Delay] --> reverb[Reverb]
//!   reverb --> gain[master gain, clamp] --> out[interleaved f32 buffer]
//! ```

// Safety dance.
#![forbid(unsafe_code)]
// Enable doc_cfg feature on docs.rs for feature-gated API documentation.
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod audio;
#[cfg(feature = "kira")]
#[cfg_attr(docsrs, doc(cfg(feature = "kira")))]
pub mod kira;
mod math;
pub mod midi;
pub mod param;
pub mod params;
pub mod pattern;
pub mod presets;
pub mod render;
pub mod sfx;
pub mod songs;

/// Doctests for the code examples in README.md (not part of the API).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}

/// Convenience re-exports for common consumers.
///
/// ```rust
/// use synthie::prelude::*;
/// ```
pub mod prelude {
    #[cfg(feature = "io")]
    pub use crate::audio::engine::{setup_audio, setup_audio_n};
    pub use crate::audio::osc::{detune_hz, midi_to_hz};
    pub use crate::audio::processor::{
        DEFAULT_MASTER_GAIN, NUM_CHANNELS, SynthProcessor, VoiceNormalization,
    };
    pub use crate::audio::sequencer::{SequencedProcessor, Sequencer};
    pub use crate::params::*;
    pub use crate::presets;
    pub use crate::presets::sid::Preset;
}
