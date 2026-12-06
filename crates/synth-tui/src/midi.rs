//! MIDI controller input: every MIDI input port found at startup plays the
//! synth.
//!
//! Channel 10 is the drum channel, where drum pads send: from note 36 up,
//! each note triggers the next hit of the drum kit, so a bank of 8 pads
//! (Akai MPK mini: 36–43) plays the whole kit but the clap. Every other
//! channel plays the synth. Controllers 70–77 are knobs (the MPK mini
//! default), controller 64 is the sustain pedal and controller 1 the
//! modulation wheel.

use crossbeam_channel::{Receiver, Sender};
use midir::{Ignore, MidiInput, MidiInputConnection};
use synthie::params::DrumHit;

/// Status nibble of a note-off message.
const NOTE_OFF: u8 = 0x80;
/// Status nibble of a note-on message.
const NOTE_ON: u8 = 0x90;
/// Status nibble of a control change message.
const CONTROL_CHANGE: u8 = 0xB0;
/// Status nibble of a pitch bend message.
const PITCH_BEND: u8 = 0xE0;
/// Channel 10 (0-based 9), the General MIDI drum channel.
const DRUM_CHANNEL: u8 = 9;
/// Controller number of the modulation wheel.
const MOD_WHEEL: u8 = 1;
/// Controller number of the sustain pedal.
const SUSTAIN: u8 = 64;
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

/// Open MIDI input connections; dropping them closes the ports.
pub struct MidiInputs {
    /// Kept alive so the ports stay open.
    connections: Vec<MidiInputConnection<()>>,
    /// Names of the connected ports, for the status bar.
    pub port_names: Vec<String>,
}

/// Connect to every MIDI input port and forward its events to the returned
/// receiver.
///
/// Ports that fail to open are skipped; no ports gives an empty set.
pub fn connect() -> (MidiInputs, Receiver<MidiEvent>) {
    let (tx, rx) = crossbeam_channel::unbounded();
    let mut inputs = MidiInputs {
        connections: Vec::new(),
        port_names: Vec::new(),
    };
    let Ok(probe) = MidiInput::new("synthie") else {
        return (inputs, rx);
    };

    for port in probe.ports() {
        let Ok(name) = probe.port_name(&port) else {
            continue;
        };
        // ALSA's loopback port; a player never sends through it.
        if name.starts_with("Midi Through") {
            continue;
        }
        // `connect` consumes the `MidiInput`, so each port needs its own.
        let Ok(mut input) = MidiInput::new("synthie") else {
            continue;
        };
        input.ignore(Ignore::All);
        if let Ok(connection) = input.connect(&port, "synthie-in", forward(tx.clone()), ()) {
            inputs.connections.push(connection);
            inputs.port_names.push(name);
        }
    }

    (inputs, rx)
}

/// Callback for one port: parses each message and sends its event.
fn forward(tx: Sender<MidiEvent>) -> impl FnMut(u64, &[u8], &mut ()) + Send + 'static {
    move |_, message, ()| {
        if let Some(event) = parse(message) {
            let _ = tx.send(event);
        }
    }
}

/// Parse a raw MIDI message; messages the synth has no use for give `None`.
///
/// A note-on with velocity 0 is a note-off, as many keyboards send it.
fn parse(message: &[u8]) -> Option<MidiEvent> {
    let [status, data1, data2, ..] = *message else {
        return None;
    };
    let (kind, channel) = (status & 0xF0, status & 0x0F);
    let (note, value) = (data1 & 0x7F, data2 & 0x7F);
    match kind {
        NOTE_ON if channel == DRUM_CHANNEL && value > 0 => {
            pad_drum(note).map(|hit| MidiEvent::Drum(hit, value))
        }
        // Drum hits are one-shots; their releases mean nothing.
        NOTE_ON | NOTE_OFF if channel == DRUM_CHANNEL => None,
        NOTE_ON if value > 0 => Some(MidiEvent::On(note)),
        NOTE_ON | NOTE_OFF => Some(MidiEvent::Off(note)),
        PITCH_BEND => Some(MidiEvent::Bend(
            ((i16::from(value) << 7) | i16::from(note)) - 8192,
        )),
        CONTROL_CHANGE if data1 == MOD_WHEEL => Some(MidiEvent::ModWheel(value)),
        CONTROL_CHANGE if data1 == SUSTAIN => Some(MidiEvent::Sustain(value >= 64)),
        CONTROL_CHANGE if KNOBS.contains(&data1) => {
            Some(MidiEvent::Knob(data1 - KNOBS.start(), value))
        }
        _ => None,
    }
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
