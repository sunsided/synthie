//! Binary entry point for `synthie-tracker`, a step sequencer for the
//! synthie engine.
//!
//! Dispatches to the terminal (`native`) or browser (`web`) runtime; both
//! share the application layer (`app`) and the sequencer (`tracker`). With
//! the `mod-import` feature, the terminal build also imports `ProTracker`
//! modules and plays the original alongside (`reference`).

#![forbid(unsafe_code)]

mod app;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(all(feature = "mod-import", not(target_arch = "wasm32")))]
mod reference;
mod tracker;
#[cfg(target_arch = "wasm32")]
mod web;

/// Number of decimated samples held in the scope display buffer.
const SCOPE_CAPACITY: usize = 512;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> anyhow::Result<()> {
    native::main()
}

#[cfg(target_arch = "wasm32")]
fn main() {
    web::main();
}
