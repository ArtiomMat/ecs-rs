#[cfg(not(feature = "loom"))] // sync doesn't yet have full compatibility with loom
pub mod amn;
pub mod core;
pub mod ecs;
pub mod game;
#[cfg(not(any(feature = "loom", feature = "shuttle")))] // Hawk will have a hard time
pub mod hawk;
pub mod mem;
pub mod mlab;
pub mod sync;
pub mod video;

use std::{sync::Arc, thread, time::Duration};

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    raw_window_handle::{HasDisplayHandle, HasWindowHandle},
    window::WindowId,
};

use crate::{
    game::{EngineEvent, Game},
    video::Window,
};

#[derive(Default)]
struct App<G>
where
    G: game::Game,
{
    game: Option<G>,
}

impl<G> ApplicationHandler for App<G>
where
    G: game::Game,
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrib = winit::window::Window::default_attributes()
            .with_resizable(true)
            .with_title(G::TITLE)
            .with_inner_size(LogicalSize::new(300, 300));

        match event_loop.create_window(attrib) {
            // TODO: On web we need to use the spawn_local thingy
            Ok(window) => {
                let window = Arc::new(Window::new(window));
                match Game::new(window) {
                    Ok(g) => self.game = Some(g),
                    Err(e) => {
                        log::error!("Failed to initialize game: {}", e);
                        event_loop.exit();
                    }
                }
            }
            Err(e) => {
                log::error!("Failed to create window: {}", e);
                event_loop.exit();
            }
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.game = None;
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let game = match &mut self.game {
            Some(game) => game,
            None => return,
        };

        match event {
            WindowEvent::CloseRequested => {
                game.handle_engine_event(EngineEvent::Quit);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                game.handle_engine_event(EngineEvent::Resize([size.width, size.height]));
            }
            WindowEvent::RedrawRequested => {
                profiling::scope!("Redraw request");

                // TODO: Remove, for now it emulates vsync
                thread::sleep(Duration::from_millis(1));
                game.handle_engine_event(EngineEvent::Draw);

                profiling::finish_frame!();
            }
            _ => {}
        }
    }
}

pub fn run_game<G>() -> anyhow::Result<()>
where
    G: Game,
{
    log::error!("LET'S RAVE | {}", G::TITLE);

    let event_loop = EventLoop::new()?;

    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::<G> { game: None };
    event_loop.run_app(&mut app)?;

    Ok(())
}
