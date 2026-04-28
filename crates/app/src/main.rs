use bevy_ecs::prelude::*;
use bevy_ecs::world::World;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
};
use dcore::{
    components::{CoreBundle, EntityType, Mana, Position},
    models::*,
    resources::*,
    systems::*,
};
use ratatui::{layout::Rect, DefaultTerminal, Frame};
use std::time::{Duration, Instant};
mod render;
use render::*;
mod helper;
use helper::*;
mod save;
use save::*;

struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(std::io::stdout(), DisableMouseCapture);
    }
}

fn main() -> std::io::Result<()> {
    // ** Create bevy app **
    //App::new();

    // ** Create world and insert resources **
    let mut world = World::new();
    world.insert_resource(ViewPort::default());
    
    world.insert_resource(CursPos::default());
    world.insert_resource(SelectedTile::default());
    world.insert_resource(GameMode::default());
    world.insert_resource(ErrorMessage::default());
    // If there's save data load, if not new
    if std::path::Path::new("save.json").exists() {
        load(&mut world);
    } else {
        // Game clock and tile map
        world.insert_resource(GameClock::default());
        world.insert_resource(TileMap::starter_dungeon(11, 10));
        // ** Spawn Core **
        let core_position = {
            let map: &TileMap = world.resource::<TileMap>();
            Position {
                x: (map.width / 2) as i32,
                y: (map.height - 2) as i32,
            }
        };
        world.spawn(CoreBundle::new(core_position));
    }

    // ** Enable terminal commands **
    execute!(std::io::stdout(), EnableMouseCapture)?;
    // Automatic disable
    let _guard = TerminalGuard;

    // ** Run terminal Game Loop **
    ratatui::run(|terminal| run_app(terminal, &mut world))
}

fn run_app(terminal: &mut DefaultTerminal, world: &mut World) -> std::io::Result<()> {
    let mut tick_schedule = Schedule::default();
    // Clock Schedule
    let tick_interval = Duration::from_millis(100);
    let mut last_tick = Instant::now();
    tick_schedule.add_systems((tick_clock, regen_core, expire_message));

    // ** Main Game Loop **
    loop {
        let size = terminal.size()?;
        let area = Rect::new(0, 0, size.width, size.height);
        // Find inner game map
        let map_inner = compute_map_inner(area);
        terminal.draw(|frame: &mut Frame<'_>| main_block(area, frame, world))?;

        // Tick interval
        while (*world.resource_mut::<GameMode>() == GameMode::Normal)
            && (last_tick.elapsed() >= tick_interval)
        {
            tick_schedule.run(world);
            last_tick += tick_interval;
        }
        // Event handlers
        if event::poll(Duration::from_millis(16))? {
            match event::read()? {
                // Key press
                Event::Key(key) => {
                    let (map_w, map_h) = {
                        let map = world.resource::<TileMap>();
                        (map.width as i32, map.height as i32)
                    };
                    let mut view = *world.resource::<ViewPort>();
                    match key.code {
                        KeyCode::Char('q') => break,
                        KeyCode::Char('w') => view.1 = (view.1 - 1).max(0),
                        KeyCode::Char('s') => view.1 = (view.1 + 1).min((map_h - map_inner.height as i32).max(0)),
                        KeyCode::Char('a') => view.0 = (view.0 - 1).max(0),
                        KeyCode::Char('d') => view.0 = (view.0 + 1).min((map_w - map_inner.width as i32).max(0)),
                        KeyCode::Esc => {
                            if *world.resource::<GameMode>() == GameMode::Move {
                                world.resource_mut::<SelectedTile>().0 = None;
                                *world.resource_mut::<GameMode>() = GameMode::Normal;
                            }
                        }
                        _ => {}
                    }
                    *world.resource_mut::<ViewPort>() = view;
                }
                // Mouse movement
                Event::Mouse(mouse) => {
                    // Get the viewport
                    let view = *world.resource::<ViewPort>();
                    // Compute the adjusted map cordinates
                    let tile_x = mouse.column as i32 - map_inner.x as i32 + view.0;
                    let tile_y = mouse.row as i32 - map_inner.y as i32 + view.1;
                    let in_bounds = {
                        let map = world.resource::<TileMap>();
                        tile_x >= 0
                            && tile_y >= 0
                            && map.in_bounds(tile_x as usize, tile_y as usize)
                    };
                    let mut curs = world.resource_mut::<CursPos>();
                    curs.0 = if in_bounds {
                        Some((tile_x, tile_y))
                    } else {
                        None
                    };
                    // Left Click
                    match mouse.kind {
                        event::MouseEventKind::Down(event::MouseButton::Left) => {
                            let mode = world.resource::<GameMode>().clone();
                            if mode == GameMode::Normal {
                                // Get core position
                                let core_pos = {
                                    let mut q = world.query::<(&EntityType, &Position)>();
                                    q.iter(&*world)
                                        .find(|(et, _)| **et == EntityType::Core)
                                        .map(|(_, p)| (p.x, p.y))
                                };
                                // Get entrance position
                                let ent_pos = world.resource::<TileMap>().get_entrance();
                                // Get selected tile and check if not optional + is either core or entrance
                                let selected = world.resource::<SelectedTile>().0;
                                let selected_is_core =
                                    selected.is_some() && selected == core_pos;
                                let selected_is_entrance =
                                    selected.is_some() && selected == ent_pos;
                                // Return button at [0]
                                if get_bt_layout(area, 0).contains(ratatui::layout::Position { x: mouse.column, y: mouse.row }) {
                                    // Reset selected tile
                                    *world.resource_mut::<SelectedTile>() = SelectedTile::default();
                                    // Set ViewPort (0,0)
                                    *world.resource_mut::<ViewPort>() = ViewPort::default();
                                // dig button at [1]
                                }  else if get_bt_layout(area, 1).contains(ratatui::layout::Position { x: mouse.column, y: mouse.row }) {
                                    // Check if selected wall is a valid dig
                                    let valid = if let Some(sl) = selected {
                                        dig_valid(world.resource::<TileMap>(), sl)
                                    } else {
                                        false
                                    };
                                    // If valid
                                    if valid {
                                        // Change map
                                        if let Some(sl) = selected {
                                            world.resource_mut::<TileMap>().expand((sl.0 as usize, sl.1 as usize));
                                        }
                                        // Clear selection
                                        world.resource_mut::<SelectedTile>().0 = None;
                                        // Reduce mana by 5
                                        let mut q = world.query::<(&EntityType, &mut Mana)>();
                                        for (et, mut mana) in q.iter_mut(world) {
                                            if *et == EntityType::Core {
                                                mana.current = mana.current.saturating_sub(5);
                                            }
                                        }
                                    } else {
                                        // If not error 
                                        let expires_at = {
                                            let c = world.resource::<GameClock>();
                                            c.day as u64 * c.ticks_per_day + c.tick + 40
                                        };
                                        let mut err = world.resource_mut::<ErrorMessage>();
                                        err.msg = Some("Invalid dig.".to_string());
                                        err.expires_at = expires_at;
                                        // reset tile
                                        *world.resource_mut::<SelectedTile>() = SelectedTile::default();
                                    }
                                // move button at [2]
                                } else if (selected_is_core || selected_is_entrance)
                                    && get_bt_layout(area, 2).contains(ratatui::layout::Position { x: mouse.column, y: mouse.row })
                                {
                                    *world.resource_mut::<GameMode>() = GameMode::Move;
                                // Else change selected tile
                                } else {
                                    let mut click = world.resource_mut::<SelectedTile>();
                                    click.0 = if in_bounds && click.0 != Some((tile_x, tile_y)) {
                                        Some((tile_x, tile_y))
                                    } else {
                                        None
                                    };
                                }
                            } else if mode == GameMode::Move && in_bounds {
                                // Determine what was originally selected
                                let selected_pos = world.resource::<SelectedTile>().0;
                                let entrance_pos = world.resource::<TileMap>().get_entrance();
                                let is_moving_entrance =
                                    selected_pos.is_some() && selected_pos == entrance_pos;
                                // Get core position as usize for wall_checker
                                let core_usize = {
                                    let mut q = world.query::<(&EntityType, &Position)>();
                                    q.iter(&*world)
                                        .find(|(et, _)| **et == EntityType::Core)
                                        .map(|(_, p)| (p.x as usize, p.y as usize))
                                };
                                let expires_at = {
                                    let c = world.resource::<GameClock>();
                                    c.day as u64 * c.ticks_per_day + c.tick + 40
                                };
                                let valid = if is_moving_entrance {
                                    // Validate entrance move with wall_checker
                                    let ok = core_usize
                                        .map(|core| {
                                            wall_checker(
                                                world.resource::<TileMap>(),
                                                (tile_x as usize, tile_y as usize),
                                                core,
                                            )
                                        })
                                        .unwrap_or(false);
                                    if !ok {
                                        let mut err = world.resource_mut::<ErrorMessage>();
                                        err.msg = Some("ERROR: Invalid wall spot.".to_string());
                                        err.expires_at = expires_at;
                                    }
                                    ok
                                } else {
                                    // Validate core move: floor, not next to entrance, reachable
                                    let is_floor = world
                                        .resource::<TileMap>()
                                        .get(tile_x as usize, tile_y as usize)
                                        .map(|t| t.kind == TileType::Floor)
                                        .unwrap_or(false);
                                    if !is_floor {
                                        let mut err = world.resource_mut::<ErrorMessage>();
                                        err.msg = Some(
                                            "ERROR: Must be moved to a floor tile.".to_string(),
                                        );
                                        err.expires_at = expires_at;
                                    }
                                    let not_door_above = tile_y == 0
                                        || world
                                            .resource::<TileMap>()
                                            .get(tile_x as usize, (tile_y - 1) as usize)
                                            .map(|t| t.kind != TileType::Entrance)
                                            .unwrap_or(true);
                                    if !not_door_above {
                                        let mut err = world.resource_mut::<ErrorMessage>();
                                        err.msg = Some("ERROR: Must be at least 1 tile away from the entrance.".to_string());
                                        err.expires_at = expires_at;
                                    }
                                    let reachable = world
                                        .resource::<TileMap>()
                                        .get_entrance()
                                        .map(|(ex, ey)| {
                                            door_to_core(
                                                world.resource::<TileMap>(),
                                                (ex as usize, ey as usize),
                                                (tile_x as usize, tile_y as usize),
                                            )
                                        })
                                        .unwrap_or(false);
                                    if !reachable && is_floor && not_door_above {
                                        let mut err = world.resource_mut::<ErrorMessage>();
                                        err.msg = Some(
                                            "ERROR: Must be reachable from the entrance."
                                                .to_string(),
                                        );
                                        err.expires_at = expires_at;
                                    }
                                    is_floor && not_door_above && reachable
                                };
                                if valid {
                                    if is_moving_entrance {
                                        // Clear old entrance tile back to wall, set new tile to entrance
                                        if let Some((ex, ey)) = entrance_pos {
                                            world.resource_mut::<TileMap>().set(
                                                ex as usize,
                                                ey as usize,
                                                Tile::new(TileType::Wall),
                                            );
                                        }
                                        world.resource_mut::<TileMap>().set(
                                            tile_x as usize,
                                            tile_y as usize,
                                            Tile::new(TileType::Entrance),
                                        );
                                    } else {
                                        // Move core entity position
                                        let mut q = world.query::<(&EntityType, &mut Position)>();
                                        for (et, mut pos) in q.iter_mut(world) {
                                            if *et == EntityType::Core {
                                                pos.x = tile_x;
                                                pos.y = tile_y;
                                            }
                                        }
                                    }
                                    world.resource_mut::<ErrorMessage>().msg = None;
                                }
                                // Return to normal and clear selection regardless
                                world.resource_mut::<SelectedTile>().0 = None;
                                *world.resource_mut::<GameMode>() = GameMode::Normal;
                            }
                        }
                        _ => {}
                    }
                }
                // Catch all
                _ => {}
            }
        }
    }

    save(world);
    Ok(())
}
