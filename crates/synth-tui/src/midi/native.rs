//! Terminal MIDI input through `midir`: every input port found at startup.

use std::time::Instant;

use crossbeam_channel::{Receiver, Sender};
use midir::{Ignore, MidiInput, MidiInputConnection};

use super::MidiEvent;

/// Open MIDI input connections; dropping them closes the ports.
pub struct MidiInputs {
    /// Kept alive so the ports stay open.
    connections: Vec<MidiInputConnection<()>>,
    /// Names of the connected ports, for the status bar.
    pub port_names: Vec<String>,
}

/// Connect to every MIDI input port and forward its events, with the moment
/// each arrived, to the returned receiver.
///
/// Ports that fail to open are skipped; no ports gives an empty set.
pub fn connect() -> (MidiInputs, Receiver<(Instant, MidiEvent)>) {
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
        if super::is_loopback(&name) {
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

/// Callback for one port: parses each message and sends its event, stamped
/// on arrival so the UI loop's polling does not blur its timing.
fn forward(tx: Sender<(Instant, MidiEvent)>) -> impl FnMut(u64, &[u8], &mut ()) + Send + 'static {
    move |_, message, ()| {
        if let Some(event) = MidiEvent::parse(message) {
            let _ = tx.send((Instant::now(), event));
        }
    }
}
