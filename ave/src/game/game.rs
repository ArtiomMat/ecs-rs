use std::sync::Arc;

use crate::{game::EngineEvent, video::Window};

pub trait Game: Sized {
    const TITLE: &str = "RAVE Game";

    fn new(window: Arc<Window>) -> anyhow::Result<Self>;
    fn handle_engine_event(&mut self, event: EngineEvent);
}
