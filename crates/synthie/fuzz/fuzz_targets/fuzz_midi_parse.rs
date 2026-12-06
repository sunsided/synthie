//! Fuzz target: `MidiMessage::parse` on untrusted bytes.
//!
//! MIDI input arrives from whatever device is plugged in, so the parser sees
//! arbitrary bytes. For any input it must not panic, every message it returns
//! must stay in the documented value ranges, and encoding that message back
//! into its three bytes must parse to the same message.

#![no_main]

use libfuzzer_sys::fuzz_target;
use synthie::midi::MidiMessage;

/// Encode `message` as the three bytes a controller would send for it.
fn encode(message: MidiMessage) -> [u8; 3] {
    match message {
        MidiMessage::NoteOn {
            channel,
            note,
            velocity,
        } => [0x90 | channel, note.0, velocity],
        MidiMessage::NoteOff { channel, note } => [0x80 | channel, note.0, 0],
        MidiMessage::ControlChange {
            channel,
            controller,
            value,
        } => [0xB0 | channel, controller, value],
        MidiMessage::PitchBend { channel, value } => {
            let raw = u16::try_from(i32::from(value) + 8192).expect("bend within 14 bits");
            let [lsb, msb] = [(raw & 0x7F) as u8, (raw >> 7) as u8];
            [0xE0 | channel, lsb, msb]
        }
    }
}

/// Whether every field of `message` lies in its documented range.
fn in_range(message: MidiMessage) -> bool {
    match message {
        MidiMessage::NoteOn {
            channel,
            note,
            velocity,
        } => channel < 16 && note.0 < 128 && (1..128).contains(&velocity),
        MidiMessage::NoteOff { channel, note } => channel < 16 && note.0 < 128,
        MidiMessage::ControlChange {
            channel,
            controller,
            value,
        } => channel < 16 && controller < 128 && value < 128,
        MidiMessage::PitchBend { channel, value } => {
            channel < 16 && (-8192..=8191).contains(&value)
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Some(message) = MidiMessage::parse(data) else {
        return;
    };

    assert!(in_range(message), "out of range: {message:?} from {data:?}");
    assert_eq!(MidiMessage::parse(&encode(message)), Some(message));
});
