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

pub use loader::Loader;
pub use parser::{Parser, FailingParser, ParseError};
pub use streamer::{Streamer, StreamError};
pub use asset::{Asset, Error};

pub mod asset;
pub mod loader;
pub mod streamer;
pub mod parser;
mod storage;
mod worker;
