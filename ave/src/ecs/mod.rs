//! # ECS
//!
//! The bread and butter of RAVE, this is what we all gathered here for.
//!
//! RAVE's various types are designed to feel right at home as components,
//! resources and events within the ECS module.

pub use system_params::{Events, LastEvent, Clean, Dirty, New, Old, Or, Query, With, Without};
pub use world::World;

pub mod borrow_checker;
pub mod entity;
pub mod storages;
pub mod system;
pub mod system_params;
pub mod world;
