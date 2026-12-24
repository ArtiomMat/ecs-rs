//! # Amnesia
//!
//! The 3rd architecutral iteration of the AVE asset managers.
//!
//! # Features
//!
//! - As usual it decouples streaming raw chunks from parsing them.
//! - Async-like API that allows you to
//!
//! Now making assets able to reference back into the loader

pub use asset::{Asset, Error};
pub use loader::{Loader, SharedLoader};
pub use parser::{LoadingParser, FailingParser, ParseError, BasicParser};
pub use streamer::{StreamError, Streamer, FsStreamer};

pub mod asset;
pub mod loader;
pub mod parser;
mod storage;
pub mod streamer;
mod worker;
