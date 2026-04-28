use bevy_ecs::prelude::*;
use crate::models::{Tile, TileType};
use serde::{Serialize, Deserialize};
// ** Global Resources **
// ** Game Mode **
#[derive(Resource, Clone, Debug, PartialEq)]
pub enum GameMode {
    Normal,
    Move,
    Dig,
    Battle,
}
impl Default for GameMode {
    fn default() -> Self {
        GameMode::Normal
    }
}

// ** Game Timer **
#[derive(Resource, Clone, Serialize, Deserialize)]
pub struct GameClock { pub tick: u64, pub ticks_per_day: u64, pub day: u32 }
impl Default for GameClock {
    fn default() -> Self {
        Self {
            tick: 0,
            ticks_per_day: 100,
            day: 1,
        }
    }
}

// ** The dungeon map **
#[derive(Resource, Clone, Serialize, Deserialize)]
pub struct TileMap { pub width: usize, pub height: usize, pub tiles: Vec<Tile> }

impl TileMap {
    pub fn new(width: usize, height: usize, fill: Tile) -> Self {
        Self {
            width,
            height,
            tiles: vec![fill; width * height],
        }
    }

    pub fn starter_dungeon(width: usize, height: usize) -> Self {
        let mut map: TileMap = Self::new(width, height, Tile::new(TileType::Wall));
        if width > 4 && height > 4 {
            for y in 1..height - 1 {
                for x in 1..width - 1 {
                    map.set(x, y, Tile::new(TileType::Floor));
                }
            }
            map.set(width / 2, 0, Tile::new(TileType::Entrance));
        }
        map
    }

    pub fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    pub fn in_bounds(&self, x: usize, y: usize) -> bool {
      x < self.width && y < self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&Tile> {
        if self.in_bounds(x, y) {
            Some(&self.tiles[self.index(x, y)])
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, tile: Tile) {
        let index = self.index(x, y);
        self.tiles[index] = tile;
    }
    
    pub fn expand(&mut self, spot: (usize, usize)) {
        let x = spot.0;
        let y = spot.1;
        // Check if not on edge and set to tile
        if self.in_bounds(x, y) && (x != (self.width-1)) && (x != 0) && (y != (self.height-1)) {
            self.set(x, y, Tile::new(TileType::Floor));
        // Check if its on bottom edge
        } else if y == (self.height-1) {
            for _ in 0..self.width {
                self.tiles.push(Tile::new(TileType::Wall));
            }
            self.height += 1;
            self.set(x, y, Tile::new(TileType::Floor));
        // Check if its on right edge
        } else if x == (self.width - 1) {
            for row in (0..self.height).rev() {
                self.tiles.insert((row + 1) * self.width, Tile::new(TileType::Wall));
            }
            self.width += 1;
            self.set(x, y, Tile::new(TileType::Floor));
        // Check if its on left edge
        } else if x == 0 {
            for row in (0..self.height).rev() {
                self.tiles.insert(row * self.width, Tile::new(TileType::Wall));
            }
            self.width += 1;
            self.set(x + 1, y, Tile::new(TileType::Floor));
        }
    }

    pub fn get_entrance(&self) -> Option<(i32, i32)> {
        for x in 0..self.width {
            if let Some(tile) = self.get(x, 0) {
                if tile.kind == TileType::Entrance {
                    return Some((x as i32, 0));
                }
            }
        }
        None
    }
}

// ** Mouse Position **
#[derive(Resource, Default)]
pub struct CursPos(pub Option<(i32, i32)>);

// ** Selected Tile **
#[derive(Resource, Default)]
pub struct SelectedTile(pub Option<(i32, i32)>);

#[derive(Resource, Default)]
pub struct ErrorMessage{ pub msg: Option<String>, pub expires_at: u64 }

#[derive(Resource, Default, Clone, Copy)]
pub struct ViewPort(pub i32, pub i32);