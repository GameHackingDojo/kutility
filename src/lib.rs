//! Reusable helper functions for GTK4 desktop applications.
//!
//! Every module is behind a feature so a consumer only compiles what it uses:
//!
//! | feature  | module      | what it provides |
//! |----------|-------------|------------------|
//! | `bytes`  | [`bytes`]   | hex parsing and formatting, hexdumps |
//! | `colour` | [`colour`]  | RGB/HSL conversion, hex strings, contrast |
//! | `consts` | [`consts`]  | memory and size constants |
//! | `fs`     | [`fs`]      | config/cache directories, path listing, sizes |
//! | `fonts`  | [`fonts`]   | installing a bundled font archive |
//! | `gtk`    | [`gtk`]     | GTK widgets, dialogs, images, channels, icons |
//! | `misc`   | [`misc`]    | durations, file sizes, strings, elevation |
//! | `threads`| [`threads`] | channels and worker threads |
//! | `update` | [`update`]  | release checking and self-replacement |
//!
//! `all` enables everything. No module knows anything about the application
//! using it: paths, names, colours and sizes are always arguments.

#[cfg(feature = "gtk")]
pub mod about;
#[cfg(feature = "bytes")]
pub mod bytes;
#[cfg(feature = "colour")]
pub mod colour;
#[cfg(feature = "consts")]
pub mod consts;
#[cfg(feature = "fonts")]
pub mod fonts;
#[cfg(feature = "fs")]
pub mod fs;
#[cfg(feature = "gtk")]
pub mod gtk;
#[cfg(feature = "misc")]
pub mod misc;
#[cfg(feature = "threads")]
pub mod threads;
#[cfg(feature = "update")]
pub mod update;

#[cfg(feature = "gtk")]
pub use about::*;

#[cfg(feature = "gtk")]
pub use gtk::*;

#[cfg(feature = "bytes")]
pub use bytes::*;

#[cfg(feature = "colour")]
pub use colour::*;

#[cfg(feature = "fs")]
pub use fs::*;

#[cfg(feature = "fonts")]
pub use fonts::*;

#[cfg(feature = "update")]
pub use update::*;

#[cfg(feature = "consts")]
pub use consts::*;

#[cfg(feature = "misc")]
pub use misc::*;

#[cfg(feature = "threads")]
pub use threads::*;
