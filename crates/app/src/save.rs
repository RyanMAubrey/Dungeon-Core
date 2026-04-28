use bevy_ecs::world::World;
use dcore::{
    components::{CoreBundle, EntityType, Glyph, Health, Mana, Name, Position},
    resources::{GameClock, TileMap},
};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize)]
pub struct SaveData {
    pub map: TileMap,
    pub clock: GameClock,
    pub core: CoreBundle,
}

pub fn save(world: &mut World) {
    let map = world.resource::<TileMap>().clone();
    let clock = world.resource::<GameClock>().clone();
    let core = {
        let mut q = world.query::<(&EntityType, &Position, &Health, &Mana, &Glyph, &Name)>();
        q.iter(world)
            .find(|(et, ..)| **et == EntityType::Core)
            .map(|(being, position, health, mana, glyph, name)| CoreBundle {
                being: being.clone(),
                position: position.clone(),
                health: health.clone(),
                mana: mana.clone(),
                glyph: glyph.clone(),
                name: name.clone(),
            })
            .expect("no core entity found")
    };
    let save_data = SaveData { map, clock, core };
    let json = serde_json::to_string_pretty(&save_data).expect("Failed to serialize!");
    fs::write("save.json", json).expect("Failed to write save file!");
}

pub fn load(world: &mut World) {
    let json = fs::read_to_string("save.json").expect("Failed to read save file!");
    let save_data: SaveData = serde_json::from_str(&json).expect("Failed to deserialize!");
    world.insert_resource(save_data.map);
    world.insert_resource(save_data.clock);
    world.spawn(save_data.core);
}
