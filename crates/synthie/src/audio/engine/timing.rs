//! Frame-accurate placement of events sent to the cpal engine.
//!
//! The audio callback runs once per hardware buffer (about 93 ms for the
//! 4096-frame buffer of [`setup_audio_silenced`]). Events applied at the
//! start of the next buffer lose their spacing: a short note's on and off
//! land on the same frame and it never sounds, and a fast run of notes
//! starts as a chord. An event sent with the time it happened (see
//! [`EventSender::try_send_at`]) instead plays at the frame matching its
//! delay after the previous buffer began. Spacing and lengths are kept, at
//! the cost of up to one buffer of extra latency.
//!
//! [`setup_audio_silenced`]: super::setup_audio_silenced

use std::time::Instant;

use crossbeam_channel::{Receiver, SendError, Sender, TrySendError, bounded};

use crate::audio::sequencer::{SequencedProcessor, Sequencer};
use crate::params::AudioEvent;

/// An [`AudioEvent`] with the moment it happened.
#[derive(Debug)]
pub struct TimedEvent {
    /// When the event happened; `None` plays it at the start of the next
    /// buffer.
    pub at: Option<Instant>,
    /// The event.
    pub event: AudioEvent,
}

/// Sending half of the engine's event channel, returned by the `setup_audio`
/// functions. Cheap to clone; every clone feeds the same stream.
#[derive(Clone, Debug)]
pub struct EventSender(Sender<TimedEvent>);

impl EventSender {
    /// A channel holding up to `capacity` events, for tests or for driving a
    /// processor without cpal.
    #[must_use]
    pub fn bounded(capacity: usize) -> (Self, Receiver<TimedEvent>) {
        let (tx, rx) = bounded(capacity);
        (Self(tx), rx)
    }

    /// Send `event` to play at the start of the next buffer, waiting while
    /// the channel is full.
    ///
    /// # Errors
    ///
    /// Fails, handing the event back, when the audio stream is gone.
    pub fn send(&self, event: AudioEvent) -> Result<(), SendError<AudioEvent>> {
        self.0
            .send(TimedEvent { at: None, event })
            .map_err(|e| SendError(e.0.event))
    }

    /// Send `event` to play at the start of the next buffer, without waiting.
    ///
    /// # Errors
    ///
    /// Fails, handing the event back, when the channel is full or the audio
    /// stream is gone.
    pub fn try_send(&self, event: AudioEvent) -> Result<(), TrySendError<AudioEvent>> {
        self.try_send_timed(None, event)
    }

    /// Send `event`, which happened at `at`, without waiting. It plays at
    /// the frame matching its delay after the previous buffer began, so a
    /// run of events keeps its spacing; see the [module docs](self).
    ///
    /// # Errors
    ///
    /// Fails, handing the event back, when the channel is full or the audio
    /// stream is gone.
    pub fn try_send_at(
        &self,
        at: Instant,
        event: AudioEvent,
    ) -> Result<(), TrySendError<AudioEvent>> {
        self.try_send_timed(Some(at), event)
    }

    /// Shared body of [`Self::try_send`] and [`Self::try_send_at`].
    fn try_send_timed(
        &self,
        at: Option<Instant>,
        event: AudioEvent,
    ) -> Result<(), TrySendError<AudioEvent>> {
        self.0
            .try_send(TimedEvent { at, event })
            .map_err(|e| match e {
                TrySendError::Full(t) => TrySendError::Full(t.event),
                TrySendError::Disconnected(t) => TrySendError::Disconnected(t.event),
            })
    }
}

/// The current time, or `None` where `std` has no clock
/// (`wasm32-unknown-unknown`); events then play at the buffer start.
#[cfg_attr(
    not(target_arch = "wasm32"),
    expect(
        clippy::unnecessary_wraps,
        reason = "`None` on wasm32, which has no clock"
    )
)]
pub(super) fn now() -> Option<Instant> {
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Some(Instant::now())
    }
}

/// Maps event times to frames of the buffer being rendered.
pub(super) struct BlockTimer {
    /// Output sample rate in Hz.
    sample_rate: f64,
    /// When the previous buffer began; events are placed relative to it.
    origin: Option<Instant>,
    /// When the current buffer began.
    start: Option<Instant>,
    /// Frame of the last placed event: later events never go before it, so
    /// the send order is kept.
    last_frame: usize,
}

impl BlockTimer {
    /// A timer for a stream running at `sample_rate` Hz.
    pub(super) fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: f64::from(sample_rate),
            origin: None,
            start: None,
            last_frame: 0,
        }
    }

    /// Start a buffer that began at `now`.
    pub(super) fn begin(&mut self, now: Option<Instant>) {
        self.origin = core::mem::replace(&mut self.start, now);
        self.last_frame = 0;
    }

    /// The frame, below `frames`, at which an event that happened at `at`
    /// plays in the current buffer.
    pub(super) fn frame(&mut self, at: Option<Instant>, frames: usize) -> usize {
        let delay = match (at, self.origin) {
            (Some(at), Some(origin)) => at.saturating_duration_since(origin).as_secs_f64(),
            _ => 0.0,
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "non-negative, and clamped to the buffer right after"
        )]
        let frame = (delay * self.sample_rate) as usize;
        self.last_frame = frame.min(frames.saturating_sub(1)).max(self.last_frame);
        self.last_frame
    }
}

/// Render `buf`, applying each of `events` at its frame in `frames`
/// (ascending, one per event, each below the buffer's frame count).
pub(super) fn render_timed<const N: usize, S: Sequencer>(
    processor: &mut SequencedProcessor<N, S>,
    events: &[AudioEvent],
    frames: &[usize],
    buf: &mut [f32],
    hw_channels: usize,
) {
    let total = buf.len() / hw_channels;
    let (mut from, mut next) = (0, 0);
    loop {
        let due = next + frames[next..].iter().take_while(|&&f| f <= from).count();
        let to = frames.get(due).map_or(total, |&f| f.min(total));
        processor.process_block(
            &events[next..due],
            &mut buf[from * hw_channels..to * hw_channels],
            hw_channels,
        );
        (from, next) = (to, due);
        if from >= total {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::audio::processor::SynthProcessor;
    use crate::params::MidiNote;

    const RATE: f32 = 48_000.0;

    #[test]
    fn events_keep_their_delay_after_the_previous_buffer() {
        let t0 = Instant::now();
        let mut timer = BlockTimer::new(RATE);
        timer.begin(Some(t0));
        assert_eq!(timer.frame(Some(t0), 4096), 0, "no origin yet");

        timer.begin(Some(t0 + Duration::from_millis(85)));
        assert_eq!(timer.frame(Some(t0 + Duration::from_millis(10)), 4096), 480);
        // Order is kept: an earlier stamp never goes before a placed event.
        assert_eq!(timer.frame(Some(t0), 4096), 480);
        assert_eq!(timer.frame(None, 4096), 480);
        assert_eq!(timer.frame(Some(t0 + Duration::from_secs(1)), 4096), 4095);
    }

    #[test]
    fn a_short_note_inside_one_buffer_sounds() {
        let note = MidiNote(64);
        let events = [AudioEvent::NoteOn(note), AudioEvent::NoteOff(note)];
        let peak = |frames: &[usize]| {
            let mut synth = SequencedProcessor::new(SynthProcessor::<4>::new(RATE), ());
            let mut buf = vec![0.0_f32; 2 * 4096];
            render_timed(&mut synth, &events, frames, &mut buf, 2);
            buf.iter().fold(0.0_f32, |m, s| m.max(s.abs()))
        };

        assert!(peak(&[0, 0]) < 1e-6, "on and off together never sound");
        assert!(peak(&[100, 2000]) > 0.01, "spaced out, the note plays");
    }

    #[test]
    fn events_before_the_first_frame_and_none_at_all_render_the_whole_buffer() {
        let mut synth = SequencedProcessor::new(SynthProcessor::<4>::new(RATE), ());
        let mut buf = vec![1.0_f32; 256];
        render_timed(&mut synth, &[], &[], &mut buf, 1);
        assert!(buf.iter().all(|&s| s == 0.0), "every frame was written");
    }
}
