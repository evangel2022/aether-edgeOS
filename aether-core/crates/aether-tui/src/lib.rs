//! Aether-EdgeOS TUI: architecture
//!
//! ```text
//!   keyboard thread ──(KeyEvent)──┐
//!                                 ▼
//!                          App::on_key ──> Action
//!                                 │
//!   worker thread ◄──(ClientRequest)┘        (IPC calls never run on the
//!        │                                    UI thread, so a slow or hung
//!        │  aether-ipc over Unix socket       daemon cannot freeze rendering)
//!        ▼
//!   (ClientReply) ──► App::on_reply
//!                                 │
//!                                 ▼
//!                            ui::render(frame)
//! ```
//!
//! ## Performance rules
//!
//! 1. **The UI thread only draws and handles keys.** All IPC happens on a
//!    worker thread; results arrive over a channel and are applied in a
//!    bounded number of steps.
//! 2. **Redraw only on change.** The event loop blocks on input with a short
//!    timeout; a frame is produced only when something changed (key, reply,
//!    tick that actually updated data). Ratatui additionally diffs cell-by-cell
//!    against the previous buffer, so unchanged regions are not repainted.
//! 3. **No polling loop.** `poll()` waits for the next event or the refresh
//!    tick, whichever comes first.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod ipc_worker;
pub mod ui;

pub use app::{Action, App, Page};
