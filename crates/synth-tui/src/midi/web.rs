//! Browser MIDI input through Web MIDI: every input port, including ones
//! plugged in later.
//!
//! The browser asks the player for permission first. Chrome and Edge do so
//! themselves, Firefox needs a site permission add-on, Safari has no Web
//! MIDI; without it the synth plays from the computer keyboard alone.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{MidiAccess, MidiInput, MidiMessageEvent};

use super::MidiEvent;
use crate::app::state::AppState;

/// Ask for MIDI access and, once granted, play every input's messages on
/// `state`. Ports connected later are picked up as they appear.
pub fn connect(state: &Rc<RefCell<AppState>>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    // Fails where the browser has no Web MIDI.
    let Ok(request) = window.navigator().request_midi_access() else {
        return;
    };

    let on_message = Closure::<dyn FnMut(MidiMessageEvent)>::new({
        let state = Rc::clone(state);
        move |event: MidiMessageEvent| {
            if let Some(event) = event.data().ok().and_then(|bytes| MidiEvent::parse(&bytes)) {
                event.apply(&mut state.borrow_mut());
            }
        }
    });
    let on_access = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new({
        let state = Rc::clone(state);
        move |access: wasm_bindgen::JsValue| {
            let Ok(access) = access.dyn_into::<MidiAccess>() else {
                return;
            };
            let handler: js_sys::Function = on_message.as_ref().clone().unchecked_into();
            listen(&access, &handler, &state);
            // A port came or went: listen to whatever is there now.
            let on_change = Closure::<dyn FnMut()>::new({
                let (access, state) = (access.clone(), Rc::clone(&state));
                move || listen(&access, &handler, &state)
            });
            access.set_onstatechange(Some(on_change.as_ref().unchecked_ref()));
            // Lives as long as the page.
            on_change.forget();
        }
    });
    // A refused request leaves the synth on the computer keyboard alone.
    let _ = request.then(&on_access);
    // Both live as long as the page.
    on_access.forget();
}

/// Send every input port's messages to `handler`, and name the ports in
/// the status bar.
fn listen(access: &MidiAccess, handler: &js_sys::Function, state: &RefCell<AppState>) {
    let mut names = Vec::new();
    for input in access.inputs().values() {
        let Ok(input) = input.and_then(JsCast::dyn_into::<MidiInput>) else {
            continue;
        };
        let name = input.name().unwrap_or_else(|| "MIDI input".to_string());
        if super::is_loopback(&name) {
            continue;
        }
        input.set_onmidimessage(Some(handler));
        names.push(name);
    }
    if !names.is_empty() {
        state.borrow_mut().status_msg = format!("MIDI: {}", names.join(", "));
    }
}
