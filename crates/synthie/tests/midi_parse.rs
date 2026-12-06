//! Properties of [`MidiMessage::parse`] over every channel voice message the
//! synth reads: note on/off, control change and pitch bend.

use proptest::prelude::*;
use synthie::midi::MidiMessage;
use synthie::params::MidiNote;

/// Status nibbles of the four message kinds `parse` understands.
const KINDS: [u8; 4] = [0x80, 0x90, 0xB0, 0xE0];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Every three-byte message of a known kind parses, on its own channel,
    /// with the high bit of both data bytes dropped.
    #[test]
    fn known_kinds_parse_with_channel_and_seven_bit_data(
        kind in prop::sample::select(KINDS.as_slice()),
        channel in 0_u8..16,
        data1: u8,
        data2: u8,
    ) {
        let message = MidiMessage::parse(&[kind | channel, data1, data2]);
        let (d1, d2) = (data1 & 0x7F, data2 & 0x7F);

        let expected = match kind {
            0x90 if d2 > 0 => MidiMessage::NoteOn { channel, note: MidiNote(d1), velocity: d2 },
            0x80 | 0x90 => MidiMessage::NoteOff { channel, note: MidiNote(d1) },
            0xB0 => MidiMessage::ControlChange { channel, controller: d1, value: d2 },
            _ => MidiMessage::PitchBend {
                channel,
                value: ((i16::from(d2) << 7) | i16::from(d1)) - 8192,
            },
        };
        prop_assert_eq!(message, Some(expected));
    }

    /// Bytes after the third never change the result.
    #[test]
    fn trailing_bytes_are_ignored(
        head in prop::array::uniform3(any::<u8>()),
        tail in prop::collection::vec(any::<u8>(), 0..8),
    ) {
        let mut bytes = head.to_vec();
        bytes.extend(tail);

        prop_assert_eq!(MidiMessage::parse(&bytes), MidiMessage::parse(&head));
    }

    /// Anything shorter than three bytes is not a message.
    #[test]
    fn short_input_reads_as_none(bytes in prop::collection::vec(any::<u8>(), 0..3)) {
        prop_assert_eq!(MidiMessage::parse(&bytes), None);
    }
}
