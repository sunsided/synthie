//! MIDI controller input, read the same way in the terminal (`native`:
//! every input port found at startup) and the browser (`web`: Web MIDI).
//!
//! Channel 10 is the drum channel, where drum pads send: from note 36 up,
//! each note triggers the next hit of the drum kit, so a bank of 8 pads
//! (Akai MPK mini: 36–43) plays the whole kit but the clap. Every other
//! channel plays the synth. Controllers 70–77 are knobs (the MPK mini
//! default), controller 64 is the sustain pedal and controller 1 the
//! modulation wheel.

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::connect;
#[cfg(target_arch = "wasm32")]
pub use web::connect;

use synthie::midi::{DRUM_CHANNEL, MOD_WHEEL, MidiMessage, SUSTAIN};
use synthie::params::DrumHit;

use crate::app::state::AppState;

/// Drum note of the first pad.
const FIRST_PAD: u8 = 36;
/// Controller numbers of the knobs, first knob first.
const KNOBS: std::ops::RangeInclusive<u8> = 70..=77;

/// What a MIDI message asks the synth to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiEvent {
    /// Key pressed: MIDI note number.
    On(u8),
    /// Key released: MIDI note number.
    Off(u8),
    /// Drum pad hit, with its velocity in `1..=127`.
    Drum(DrumHit, u8),
    /// Sustain pedal down (`true`) or up.
    Sustain(bool),
    /// Knob (0-based) turned to a value in `0..=127`.
    Knob(u8, u8),
    /// Modulation wheel moved to a value in `0..=127`.
    ModWheel(u8),
    /// Pitch bend wheel moved to a value in `-8192..=8191`, 0 centred.
    Bend(i16),
}

impl MidiEvent {
    /// Read a raw MIDI message; messages the synth has no use for give
    /// `None`.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        Some(match MidiMessage::parse(bytes)? {
            MidiMessage::NoteOn {
                channel: DRUM_CHANNEL,
                note,
                velocity,
            } => Self::Drum(pad_drum(note.0)?, velocity),
            // Drum hits are one-shots; their releases mean nothing.
            MidiMessage::NoteOff {
                channel: DRUM_CHANNEL,
                ..
            } => return None,
            MidiMessage::NoteOn { note, .. } => Self::On(note.0),
            MidiMessage::NoteOff { note, .. } => Self::Off(note.0),
            MidiMessage::PitchBend { value, .. } => Self::Bend(value),
            MidiMessage::ControlChange {
                controller, value, ..
            } => match controller {
                MOD_WHEEL => Self::ModWheel(value),
                SUSTAIN => Self::Sustain(value >= 64),
                knob if KNOBS.contains(&knob) => Self::Knob(knob - KNOBS.start(), value),
                _ => return None,
            },
        })
    }

    /// Play the event on `state`.
    pub fn apply(self, state: &mut AppState) {
        match self {
            Self::On(note) => state.note_on(note),
            Self::Off(note) => state.note_release(note),
            Self::Drum(hit, velocity) => {
                // Square root: pads read soft, and a light tap should still be heard.
                state.drum(hit, (f32::from(velocity) / 127.0).sqrt());
            }
            Self::Sustain(down) => state.set_sustain(down),
            Self::Knob(knob, value) => state.turn_knob(usize::from(knob), f32::from(value) / 127.0),
            Self::ModWheel(value) => state.mod_wheel(f32::from(value) / 127.0),
            Self::Bend(value) => state.bend_wheel(f32::from(value) / 8192.0),
        }
    }
}

/// Whether the port named `name` is ALSA's loopback port, which a player
/// never sends through.
fn is_loopback(name: &str) -> bool {
    name.starts_with("Midi Through")
}

/// The drum hit of the pad sending `note`: pads from [`FIRST_PAD`] up walk
/// through [`DrumHit::ALL`], wrapping around.
fn pad_drum(note: u8) -> Option<DrumHit> {
    let pad = usize::from(note.checked_sub(FIRST_PAD)?);
    Some(DrumHit::ALL[pad % DrumHit::ALL.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(bytes: &[u8]) -> Option<MidiEvent> {
        MidiEvent::parse(bytes)
    }

    #[test]
    fn parses_note_on_and_both_note_off_forms() {
        assert_eq!(parse(&[0x90, 60, 100]), Some(MidiEvent::On(60)));
        assert_eq!(parse(&[0x9F, 61, 1]), Some(MidiEvent::On(61)));
        assert_eq!(parse(&[0x80, 60, 64]), Some(MidiEvent::Off(60)));
        assert_eq!(parse(&[0x93, 62, 0]), Some(MidiEvent::Off(62)));
    }

    #[test]
    fn drum_channel_notes_hit_drums_on_note_on_only() {
        // Bank A (36–43) plays the kit in order; bank B starts with the clap.
        assert_eq!(
            parse(&[0x99, 36, 90]),
            Some(MidiEvent::Drum(DrumHit::Kick, 90))
        );
        assert_eq!(
            parse(&[0x99, 43, 9]),
            Some(MidiEvent::Drum(DrumHit::TomHigh, 9))
        );
        assert_eq!(
            parse(&[0x99, 44, 90]),
            Some(MidiEvent::Drum(DrumHit::Clap, 90))
        );
        assert_eq!(
            parse(&[0x99, 45, 90]),
            Some(MidiEvent::Drum(DrumHit::Kick, 90))
        );
        assert_eq!(parse(&[0x89, 36, 0]), None);
        assert_eq!(parse(&[0x99, 36, 0]), None);
        assert_eq!(parse(&[0x99, 35, 90]), None);
    }

    #[test]
    fn parses_sustain_and_knobs() {
        assert_eq!(parse(&[0xB0, 64, 127]), Some(MidiEvent::Sustain(true)));
        assert_eq!(parse(&[0xB0, 64, 0]), Some(MidiEvent::Sustain(false)));
        assert_eq!(parse(&[0xB0, 70, 40]), Some(MidiEvent::Knob(0, 40)));
        assert_eq!(parse(&[0xB0, 73, 127]), Some(MidiEvent::Knob(3, 127)));
    }

    #[test]
    fn parses_pitch_bend_and_mod_wheel() {
        assert_eq!(parse(&[0xE0, 0, 64]), Some(MidiEvent::Bend(0)));
        assert_eq!(parse(&[0xE0, 0, 0]), Some(MidiEvent::Bend(-8192)));
        assert_eq!(parse(&[0xE0, 127, 127]), Some(MidiEvent::Bend(8191)));
        assert_eq!(parse(&[0xB0, 1, 99]), Some(MidiEvent::ModWheel(99)));
    }

    #[test]
    fn ignores_other_and_truncated_messages() {
        assert_eq!(parse(&[0xB0, 7, 127]), None); // channel volume
        assert_eq!(parse(&[0xD0, 10, 0]), None); // channel pressure
        assert_eq!(parse(&[0x90, 60]), None);
        assert_eq!(parse(&[]), None);
    }
}
