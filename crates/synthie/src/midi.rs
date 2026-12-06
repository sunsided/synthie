//! Live MIDI input: the raw bytes of one MIDI message, as a controller sends
//! it through `midir`, Web MIDI or a serial port, read into a [`MidiMessage`].
//!
//! Opening ports is left to the application; this module only reads what
//! arrives. Each call takes one complete message: the three-byte channel
//! voice messages the synth can use. Everything else (aftertouch, program
//! change, system and system-exclusive messages, truncated input) reads as `None`.
//!
//! ```rust
//! use synthie::midi::MidiMessage;
//! use synthie::params::MidiNote;
//!
//! // Note-on, channel 1, middle C, velocity 100.
//! assert_eq!(
//!     MidiMessage::parse(&[0x90, 60, 100]),
//!     Some(MidiMessage::NoteOn { channel: 0, note: MidiNote(60), velocity: 100 })
//! );
//! ```

use crate::params::MidiNote;

/// The General MIDI drum channel: channel 10, 0-based 9.
pub const DRUM_CHANNEL: u8 = 9;

/// Controller number of the modulation wheel.
pub const MOD_WHEEL: u8 = 1;

/// Controller number of the sustain pedal; values from 64 up mean down.
pub const SUSTAIN: u8 = 64;

/// Status nibble of a note-off message.
const NOTE_OFF: u8 = 0x80;
/// Status nibble of a note-on message.
const NOTE_ON: u8 = 0x90;
/// Status nibble of a control change message.
const CONTROL_CHANGE: u8 = 0xB0;
/// Status nibble of a pitch bend message.
const PITCH_BEND: u8 = 0xE0;

/// One MIDI channel voice message. Channels are 0-based (`0..=15`), data
/// values 7-bit (`0..=127`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiMessage {
    /// A key went down.
    NoteOn {
        /// Channel, 0-based.
        channel: u8,
        /// Key.
        note: MidiNote,
        /// How hard the key was struck, `1..=127`.
        velocity: u8,
    },
    /// A key came up. A note-on with velocity 0 reads as this, as many
    /// keyboards send it.
    NoteOff {
        /// Channel, 0-based.
        channel: u8,
        /// Key.
        note: MidiNote,
    },
    /// A knob, wheel, pedal or button moved.
    ControlChange {
        /// Channel, 0-based.
        channel: u8,
        /// Controller number, e.g. [`MOD_WHEEL`] or [`SUSTAIN`].
        controller: u8,
        /// New value.
        value: u8,
    },
    /// The pitch bend wheel moved.
    PitchBend {
        /// Channel, 0-based.
        channel: u8,
        /// Position in `-8192..=8191`, 0 centred.
        value: i16,
    },
}

impl MidiMessage {
    /// Read one MIDI message; see the [module docs](self) for what reads as
    /// `None`. Bytes after the third are ignored.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let [status, data1, data2, ..] = *bytes else {
            return None;
        };
        let (kind, channel) = (status & 0xF0, status & 0x0F);
        let (data1, data2) = (data1 & 0x7F, data2 & 0x7F);
        Some(match kind {
            NOTE_ON if data2 > 0 => Self::NoteOn {
                channel,
                note: MidiNote(data1),
                velocity: data2,
            },
            NOTE_ON | NOTE_OFF => Self::NoteOff {
                channel,
                note: MidiNote(data1),
            },
            CONTROL_CHANGE => Self::ControlChange {
                channel,
                controller: data1,
                value: data2,
            },
            PITCH_BEND => Self::PitchBend {
                channel,
                value: ((i16::from(data2) << 7) | i16::from(data1)) - 8192,
            },
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_note_on_and_both_note_off_forms() {
        assert_eq!(
            MidiMessage::parse(&[0x9F, 61, 1]),
            Some(MidiMessage::NoteOn {
                channel: 15,
                note: MidiNote(61),
                velocity: 1
            })
        );
        for bytes in [[0x80, 60, 64], [0x90, 60, 0]] {
            assert_eq!(
                MidiMessage::parse(&bytes),
                Some(MidiMessage::NoteOff {
                    channel: 0,
                    note: MidiNote(60)
                })
            );
        }
    }

    #[test]
    fn reads_controllers_and_pitch_bend() {
        assert_eq!(
            MidiMessage::parse(&[0xB3, SUSTAIN, 127]),
            Some(MidiMessage::ControlChange {
                channel: 3,
                controller: SUSTAIN,
                value: 127
            })
        );
        for (lsb, msb, value) in [(0, 64, 0), (0, 0, -8192), (127, 127, 8191)] {
            assert_eq!(
                MidiMessage::parse(&[0xE0, lsb, msb]),
                Some(MidiMessage::PitchBend { channel: 0, value })
            );
        }
    }

    #[test]
    fn ignores_other_and_truncated_messages() {
        assert_eq!(MidiMessage::parse(&[0xD0, 10, 0]), None); // channel pressure
        assert_eq!(MidiMessage::parse(&[0xF8, 0, 0]), None); // clock
        assert_eq!(MidiMessage::parse(&[0x90, 60]), None);
        assert_eq!(MidiMessage::parse(&[]), None);
    }

    #[test]
    fn data_bytes_lose_a_stray_high_bit() {
        assert_eq!(
            MidiMessage::parse(&[0x90, 0xBC, 0xE4]),
            Some(MidiMessage::NoteOn {
                channel: 0,
                note: MidiNote(60),
                velocity: 100
            })
        );
    }
}
