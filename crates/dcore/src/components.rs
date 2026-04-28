use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use crate::models::{CreatureType, Personality};

#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EntityType {
    Core,
    Creature,
    Adventurer,
}

// ** Core **
#[derive(Bundle, Serialize, Deserialize)]
pub struct CoreBundle {
    pub being: EntityType,
    pub name: Name,
    pub position: Position,
    pub health: Health,
    pub mana: Mana,
    pub glyph: Glyph,
}
impl CoreBundle {
    pub fn new(position: Position) -> Self {
        Self {
            being: EntityType::Core,
            name: Name::new(""),
            position: position,
            health: Health::default(),
            mana: Mana::default(),
            glyph: Glyph::new('*'),
        }
    }
}

// ** Creature Bundle
#[derive(Bundle, Serialize, Deserialize)]
pub struct CreatureBundle {
    pub being: EntityType,
    pub name: Name,
    pub position: Position,
    pub health: Health,
    pub mana: Mana,
    pub glyph: Glyph,
}
impl CreatureBundle {
    pub fn new(position: Position) -> Self {
        Self {
            being: EntityType::Creature,
            name: Name::new(""),
            position: position,
            health: Health::default(),
            mana: Mana::default(),
            glyph: Glyph::new('*'),
        }
    }
}


// ** Position **
#[derive(Component, Clone, Serialize, Deserialize)]
pub struct Position { pub x: i32, pub y: i32 }

// ** Living **
#[derive (Component, Clone)]
pub struct Creature { pub species: CreatureType, pub personality: Personality }

#[derive (Component, Clone, Serialize, Deserialize)]
pub struct Name(pub String);
impl Name {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
}

#[derive (Component, Clone, Serialize, Deserialize)]
pub struct Glyph(pub char);
impl Glyph {
    pub fn new(value: impl Into<char>) -> Self {
        Self(value.into())
    }
}

#[derive (Component, Clone, Serialize, Deserialize)]
pub struct Health { pub current: u32, pub max: u32, pub regen_rate: f32, pub regen_buffer: f32 }
impl Default for Health {
    fn default() ->  Self {
        Self {
            current: 5,
            max: 5,
            regen_rate: 1.0,
            regen_buffer: 0.0,
        }
    }
}
impl Health {
    pub fn tick_regen(&mut self) {
        if self.current >= self.max { return; }
        self.regen_buffer += self.regen_rate;
        while self.regen_buffer >= 1.0 && self.current < self.max {
            self.current += 1;
            self.regen_buffer -= 1.0;
        }
    }
}

#[derive (Component, Clone, Serialize, Deserialize)]
pub struct Mana { pub current: u32, pub max: u32, pub regen_rate: f32, pub regen_buffer: f32 }
impl Default for Mana {
    fn default() ->  Self {
        Self {
            current: 5,
            max: 5,
            regen_rate: 0.0,
            regen_buffer: 0.0,
        }
    }
}
impl Mana {
    pub fn tick_regen(&mut self) {
        if self.current >= self.max { return; }
        self.regen_buffer += self.regen_rate;
        while self.regen_buffer >= 1.0 && self.current < self.max {
            self.current += 1;
            self.regen_buffer -= 1.0;
        }
    }
}
