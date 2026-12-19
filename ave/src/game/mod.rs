//! # Game
//!
//! The game should start here, by implementing the [`Game`] trait for a struct
//! that would represent the game state.

pub use game::Game;
pub use engine_event::EngineEvent;

pub mod engine_event;
pub mod game;
