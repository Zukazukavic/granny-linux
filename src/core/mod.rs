//! The core of the launcher.
//!
//! Everything that does not depend on the user interface lives here: the
//! configuration model, the readers and writers for the upstream file
//! formats, the discovery of the runtimes and the launch pipeline.

// The core is written like a small library: a few helpers are only used by
// the tests or describe a part of the file formats that the user interface
// does not show (yet).
#![allow(dead_code)]

pub mod authenticode;
pub mod defaults;
pub mod dialog;
pub mod ini;
pub mod launch;
pub mod paths;
pub mod persist;
pub mod proton;
pub mod steam;
pub mod store;
pub mod vdf;
pub mod winpath;
pub mod xml;
