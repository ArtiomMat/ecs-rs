use std::{io::BufRead, sync::Arc, time::Instant};

use ave::{
    amn::{self, BasicParser, FsStreamer, Loader, ParseError}, ecs::{self, LastEvent, system_params::Events}, hawk::{self, Camera, GpuDevice, Mesh, Object, ProjectionOptions, mesh::MeshParser}, mlab::{Affine3, EulerRot, Quat, Rigid3, Vec3}, video::{self, Window},
};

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

struct Camera2 {
    x: u32,
}

fn check_enemy_and_player(
    camera: &mut Camera2,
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

fn fucker(event: LastEvent<u32>, events: ecs::Events<u32>, camera: &mut Camera2) {
    log::info!("fucker() Called with {}", *event);

    log::info!("fucker() all events {:?}", events.collect::<Vec<&u32>>());
}

fn fucker2(event: LastEvent<u32>, camera: &mut Camera2) {
    log::info!("fucker2() Called with {}", *event);
}
struct StringParser {}

impl BasicParser for StringParser {
    fn parse(&self, r: &mut dyn BufRead) -> Result<String, ParseError> {
        let mut s = String::new();
        r.read_to_string(&mut s)
            .map_err(|e| ParseError::InvalidFormat(e.to_string()))?;
        Ok(s)
    }

    type Parsed = String;
}

pub struct FuckmanGame {
    gpu: GpuDevice,
    loader: Loader,
    camera: Camera,
    window: Arc<Window>,
    object: Object,
    start: Instant,
}

impl ave::game::Game for FuckmanGame {
    const TITLE: &str = "Fuckman";

    fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let mut loader = amn::Loader::new()?;

        let gpu = hawk::GpuDevice::new(window.clone(), window.size())?;

        loader.push_streamer(FsStreamer::new("./"));

        loader.replace_parser(StringParser {});
        loader.replace_parser(MeshParser::new(&gpu));

        loader.load::<Mesh>("mesh/null3");
        // loader.load::<String>("mesh/null2");
        // let asset = loader.load_sync::<String>("Cargo.lock");
        // let asset = loader.load::<String>("Cargo.lock");
        // let asset = loader.load::<String>("Cargo.lock");
        // let asset = loader.load_sync::<String>(".gitignore");
        // let asset = loader.load::<String>(".gitignore");

        let cube_asset = loader.load::<Mesh>("data/her.glb");

        // let v = asset.get();
        // log::info!("Asset before waiting: {:?}", v);
        // let v = cube_asset.wait();
        // log::info!("Asset after waiting: {:?}", v);

        let mut object = Object::new(&gpu, cube_asset);

        let mut world = ecs::World::new();
        let e = world.spawn();
        world.insert_component(e, Health(32.0))?;
        world.insert_component(e, EnemyTag)?;
        world.insert_component(e, Glyph('a'))?;
        let e2 = world.spawn();
        world.insert_component(e2, Health(33.0))?;
        world.insert_component(e2, Glyph('b'))?;
        world.insert_component(e2, PlayerTag)?;
        let e3 = world.spawn();
        world.insert_component(e3, Health(34.0))?;
        world.insert_component(e3, Glyph('c'))?;

        world.insert_global(Camera2 { x: 10 });

        world.run_system(check_enemy_and_player).unwrap();

        world
            .get_event_storage_mut::<u32>()
            .push_event_listener(fucker);
        world
            .get_event_storage_mut::<u32>()
            .push_event_listener(fucker2);

        world.push_event(0u32);
        world.push_event(1u32);
        world.push_event(2u32);

        let mut camera = Camera::new(
            &gpu,
            ProjectionOptions {
                fov: 75.0f32.to_radians(),
                near: 0.001,
                far: 1000.0,
            },
        );

        camera.transform(Rigid3::from_translation(Vec3{ x: 0.0, y: 0.0, z: -1.0 }));

        Ok(Self {
            loader,
            gpu,
            window,
            camera,
            object,
            start: Instant::now(),
        })
    }

    fn handle_engine_event(&mut self, event: ave::game::EngineEvent) {
        match event {
            ave::game::EngineEvent::Quit => {}
            ave::game::EngineEvent::Resize(size) => {
                self.gpu.resize(size);
                self.camera.resize(&self.gpu, size, None);
            }
            ave::game::EngineEvent::Draw => {
                let t = self.start.elapsed().as_secs_f32().cos();
                self.object.transform.translation = Vec3::new(0.0, 0.0, -5.0);
                self.object.transform.rotation = Quat::from_euler(EulerRot::XYZ, 0.0, t, 0.0);

                if let Some(frame) = self.gpu.begin_frame().expect("Failed to begin frame") {
                    self.camera.render(&frame, true, |r| {
                        r.object(&self.object);
                        r.persist_lights();
                    });
                    // self.camera.render(&frame, false, |r| {});
                    frame.end();
                };

                self.window.refresh();
            }
        }
    }
}

fn main() -> anyhow::Result<()> {
    ave::core::log::apply_logger(log::Level::Info)?;

    // TODO: profiling is probably unnecessary, just switch to full on puffin.

    // NOTE: Easiest way to view this is puffin_viewer and then connect to the
    // server.
    // Though I don't like that it depends on every fucking crate in existance.
    #[cfg(feature = "profile-with-puffin")]
    let _puffin_server = {
        profiling::puffin::set_scopes_on(true); // Glue between profiling and puffin.
        let server_addr = format!("127.0.0.1:{}", puffin_http::DEFAULT_PORT);
        let server = puffin_http::Server::new(&server_addr).unwrap();
        log::info!("Puffin server listening on {server_addr}");
        server
    };

    ave::run_game::<FuckmanGame>()
}
