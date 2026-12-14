use std::{io::BufRead, sync::Arc, thread, time::Duration};

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    raw_window_handle::{HasDisplayHandle, HasWindowHandle},
    window::WindowId,
};

use crate::{
    amn::{FsStreamer, ParseError, Parser},
    game::Game,
    video::Window,
};

mod mlab;
mod amn;
mod core;
mod ecs;
mod game;
mod hawk;
mod mem;
mod sync;
mod video;

#[derive(Debug, Clone, Copy)]
struct Health(f32);
struct Transform {
    position: [f32; 3],
    rotation: [f32; 3],
}
#[derive(Debug, Clone, Copy)]
struct Glyph(char);

#[derive(Debug, Clone, Copy)]
struct PlayerTag;
#[derive(Debug, Clone, Copy)]
struct EnemyTag;

struct Camera {
    x: u32,
}

fn check_enemy_and_player(
    camera: &mut Camera,
    players: ecs::Query<(&PlayerTag, ecs::Or<(ecs::New<Glyph>, ecs::With<Glyph>)>)>,
    enemies: ecs::Query<(&EnemyTag, &Glyph)>,
) {
    log::debug!("{}", camera.x);
    for x in players.iter() {
        log::debug!("PLAYER: {:?} {:?}", x.0, x.1);
    }
    for x in enemies.iter() {
        log::debug!("ENEMY: {:?} {:?}", x.0, x.1);
    }
}

struct StringParser {}

impl Parser for StringParser {
    fn parse(&self, r: &mut dyn BufRead) -> Result<String, ParseError> {
        let mut s = String::new();
        r.read_to_string(&mut s)
            .map_err(|e| ParseError::InvalidFormat(e.to_string()))?;
        Ok(s)
    }

    type Parsed = String;
}
//
// fn main() -> anyhow::Result<()> {
//     core::log::apply_logger()?;
//     log::error!("LET'S RAVE");
//
//     let mut loader = amn::Loader::new()?;
//
//     loader.push_streamer(FsStreamer::new("./"));
//
//     loader.replace_parser(StringParser {});
//
//     loader.load::<String>("mesh/null3");
//     loader.load::<String>("mesh/null2");
//     let asset = loader.load::<String>("Cargo.lock");
//     let asset = loader.load::<String>("Cargo.lock");
//     let asset = loader.load::<String>("Cargo.lock");
//     let asset = loader.load::<String>("Cargo.lock");
//
//     let v = asset.get();
//     log::info!("Asset before waiting: {:?}", v);
//     let v = asset.wait();
//     log::info!("Asset after waiting: {:?}", v);
//
//     let mut world = ecs::World::new();
//     let e = world.spawn();
//     world.insert_component(e, Health(32.0))?;
//     world.insert_component(e, EnemyTag)?;
//     world.insert_component(e, Glyph('a'))?;
//     let e2 = world.spawn();
//     world.insert_component(e2, Health(33.0))?;
//     world.insert_component(e2, Glyph('b'))?;
//     world.insert_component(e2, PlayerTag)?;
//     let e3 = world.spawn();
//     world.insert_component(e3, Health(34.0))?;
//     world.insert_component(e3, Glyph('c'))?;
//
//     world.insert_global(Camera { x: 10 });
//
//     world.run_system(check_enemy_and_player).unwrap();
//
//     // thread::sleep(Duration::from_millis(1000));
//
//     Ok(())
// }

#[derive(Default)]
struct App {
    game: Option<Game>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrib = winit::window::Window::default_attributes()
            .with_resizable(true)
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
                game.handle_engine_event(video::Event::Quit);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                game.handle_engine_event(video::Event::Resize([size.width, size.height]));
            }
            WindowEvent::RedrawRequested => {
                // TODO: Remove, for now it emulates vsync
                thread::sleep(Duration::from_millis(33));
                game.handle_engine_event(video::Event::Draw);
            }
            _ => {}
        }
    }
}

fn main() -> anyhow::Result<()> {
    core::log::apply_logger()?;
    log::error!("LET'S RAVE");

    let event_loop = EventLoop::new()?;

    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = App::default();
    event_loop.run_app(&mut app)?;

    Ok(())
}
