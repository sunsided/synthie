//! A sixteen-bar chiptune on the PWM Lead preset: a C–G–Am–F chord
//! progression, a quarter-note melody on top, and kick plus hi-hats.
//!
//! Every event is scheduled up front and sent from the main thread.
//!
//! ```sh
//! cargo run -p synthie --example tune
//! ```

use std::time::{Duration, Instant};

use anyhow::Result;
use synthie::audio::engine::setup_audio;
use synthie::params::{AudioEvent, DrumHit};
use synthie::presets::sid::Preset;

/// Tempo in beats per minute.
const BPM: f32 = 110.0;
/// Length of the tune in bars.
const BARS: usize = 16;
/// Beats in one 4/4 bar.
const BEATS_PER_BAR: f32 = 4.0;
/// How long each chord sounds, in beats; just under a bar so chords don't overlap.
const CHORD_HOLD_BEATS: f32 = 3.7;
/// How long each melody note sounds, in beats.
const MELODY_HOLD_BEATS: f32 = 0.85;
/// Beat positions of the four melody notes inside a bar.
const BEAT_OFFSETS: [f32; 4] = [0.0, 1.0, 2.0, 3.0];

#[derive(Clone, Copy)]
/// What a [`TimedEvent`] does; note payloads are MIDI note numbers.
enum ScheduledKind {
    /// Start a note.
    NoteOn(u8),
    /// Release a note.
    NoteOff(u8),
    /// Trigger a drum-machine hit.
    Drum(DrumHit),
}

#[derive(Clone, Copy)]
/// One scheduled event of the tune.
struct TimedEvent {
    /// Offset from the start of the tune.
    at: Duration,
    /// What happens at [`TimedEvent::at`].
    kind: ScheduledKind,
}

/// Converts `n` beats at [`BPM`] into wall-clock time.
fn beats(n: f32) -> Duration {
    Duration::from_secs_f32(n * 60.0 / BPM)
}

/// Kick on beats 1 and 3 plus eighth hi-hats, the last one open, for every bar.
fn build_drum_pattern() -> Vec<TimedEvent> {
    let mut drum_events = Vec::with_capacity(BARS * 10);
    let hat_offsets: [f32; 8] = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5];

    for (_bar_idx, bar_u8) in (0..BARS).zip(0u8..) {
        let bar_start_beats = f32::from(bar_u8) * BEATS_PER_BAR;

        drum_events.push(TimedEvent {
            at: beats(bar_start_beats),
            kind: ScheduledKind::Drum(DrumHit::Kick),
        });
        drum_events.push(TimedEvent {
            at: beats(bar_start_beats + 2.0),
            kind: ScheduledKind::Drum(DrumHit::Kick),
        });

        for offset in hat_offsets {
            let hit = if (offset - 3.5).abs() < f32::EPSILON {
                DrumHit::HiHatOpen
            } else {
                DrumHit::HiHatClosed
            };
            drum_events.push(TimedEvent {
                at: beats(bar_start_beats + offset),
                kind: ScheduledKind::Drum(hit),
            });
        }
    }

    drum_events
}

/// Chords, melody and drums for all [`BARS`] bars, sorted by time.
fn build_tune() -> Vec<TimedEvent> {
    let progression: [[u8; 3]; 4] = [
        [60, 64, 67], // C major
        [55, 59, 62], // G major
        [57, 60, 64], // A minor
        [53, 57, 60], // F major
    ];

    let melody: [u8; 16] = [
        72, 74, 76, 79, 76, 74, 72, 71, 72, 74, 76, 79, 81, 79, 76, 74,
    ];

    let mut events = Vec::with_capacity(BARS * 3 * 2 + BARS * 4 * 2);

    for (bar_idx, bar_u8) in (0..BARS).zip(0u8..) {
        let chord = progression[bar_idx % progression.len()];
        let bar_start_beats = f32::from(bar_u8) * BEATS_PER_BAR;

        for note in chord {
            events.push(TimedEvent {
                at: beats(bar_start_beats),
                kind: ScheduledKind::NoteOn(note),
            });
            events.push(TimedEvent {
                at: beats(bar_start_beats + CHORD_HOLD_BEATS),
                kind: ScheduledKind::NoteOff(note),
            });
        }

        for (beat_idx, beat_offset) in BEAT_OFFSETS.into_iter().enumerate() {
            let step = bar_idx * 4 + beat_idx;
            let note = melody[step % melody.len()];
            let start = bar_start_beats + beat_offset;
            events.push(TimedEvent {
                at: beats(start),
                kind: ScheduledKind::NoteOn(note),
            });
            events.push(TimedEvent {
                at: beats(start + MELODY_HOLD_BEATS),
                kind: ScheduledKind::NoteOff(note),
            });
        }
    }

    events.extend(build_drum_pattern());
    events.sort_by_key(|event| event.at);
    events
}

fn main() -> Result<()> {
    let (_stream, event_tx, _scope_rx) = setup_audio()?;

    event_tx.send(AudioEvent::LoadPatch(Box::new(Preset::PwmLead.params())))?;

    let events = build_tune();
    let started = Instant::now();

    for event in events {
        let deadline = started + event.at;
        let now = Instant::now();
        if deadline > now {
            std::thread::sleep(deadline.duration_since(now));
        }

        let audio_event = match event.kind {
            ScheduledKind::NoteOn(midi) => AudioEvent::NoteOn(midi.into()),
            ScheduledKind::NoteOff(midi) => AudioEvent::NoteOff(midi.into()),
            ScheduledKind::Drum(hit) => AudioEvent::Drum(hit),
        };
        event_tx.send(audio_event)?;
    }

    std::thread::sleep(beats(2.0));
    event_tx.send(AudioEvent::Panic)?;
    std::thread::sleep(Duration::from_millis(120));

    Ok(())
}
