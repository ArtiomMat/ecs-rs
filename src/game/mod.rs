use std::{io::BufRead, thread, time::Duration};


use crate::{amn::{self, FsStreamer, ParseError, Parser}, ecs};

pub struct Game {}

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

impl Game {
    pub fn new() -> anyhow::Result<Self> {
        let mut loader = amn::Loader::new()?;

        loader.push_streamer(FsStreamer::new("./"));

        loader.replace_parser(StringParser {});

        loader.load::<String>("mesh/null3");
        loader.load::<String>("mesh/null2");
        let asset = loader.load::<String>("Cargo.lock");
        let asset = loader.load::<String>("Cargo.lock");
        let asset = loader.load::<String>("Cargo.lock");
        let asset = loader.load::<String>("Cargo.lock");

        let v = asset.get();
        log::info!("Asset before waiting: {:?}", v);
        let v = asset.wait();
        log::info!("Asset after waiting: {:?}", v);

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

        world.insert_global(Camera { x: 10 });

        world.run_system(check_enemy_and_player).unwrap();

        Ok(Self{})
    }
}
