use bevy_ecs::world::World;
use dcore::{
    components::{EntityType, Glyph, Health, Mana, Position},
    resources::*,
};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};
use std::collections::HashMap;

pub fn compute_map_inner(area: Rect) -> Rect {
    let game_area = Rect::new(
        area.x + area.width.saturating_sub(80) / 2,
        area.y + area.height.saturating_sub(23) / 2,
        80.min(area.width),
        23.min(area.height),
    );
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(23), Constraint::Length(10)])
        .split(game_area);
    let inner_one = Block::default().borders(Borders::ALL).inner(outer[0]);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(14), Constraint::Min(0)])
        .split(inner_one)[0]
}

pub fn main_block(terminal_area: Rect, frame: &mut Frame, world: &mut World) {
    // Center the game area
    let game_area = Rect::new(
        terminal_area.x + terminal_area.width.saturating_sub(80) / 2,
        terminal_area.y + terminal_area.height.saturating_sub(23) / 2,
        80.min(terminal_area.width),
        23.min(terminal_area.height),
    );
    // Whole area and layout
    let outer: std::rc::Rc<[ratatui::prelude::Rect]> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(23), Constraint::Length(10)])
        .split(game_area);
    let main_block = Block::default().title("Dungeon").borders(Borders::ALL);
    // Set inner to the map and inspector
    let inner_one = main_block.inner(outer[0]);
    // Render main block
    frame.render_widget(main_block, outer[0]);
    // Inner block 1
    let inner_one_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(14), Constraint::Min(0)])
        .split(inner_one);
    // Side panel: inspect on top, future panel below
    let side_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(inner_one_layout[1]);
    let side_bottom = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(33), Constraint::Percentage(33), Constraint::Percentage(33)])
        .split(side_layout[1]);
    // Compute map block
    // Entity query
    let mut entity_query = world.query::<(&EntityType, &Position, &Glyph)>();
    let mut entity_glyphs = HashMap::new();
    let mut core_pos: Option<(i32, i32)> = None;
    for (entity_type, position, glyph) in entity_query.iter(&*world) {
        entity_glyphs.insert((position.x, position.y), glyph.0);
        if *entity_type == EntityType::Core {
            core_pos = Some((position.x, position.y));
        }
    }
    // Tile Map Creation/Spawned creatures
    let cursor: &CursPos = world.resource::<CursPos>();
    let selected: &SelectedTile = world.resource::<SelectedTile>();
    let selected_is_core = selected.0.is_some() && selected.0 == core_pos;
    // Checker for block
    let map: &TileMap = world.resource::<TileMap>();
    let selected_is_entrance = selected.0.is_some() && selected.0 == map.get_entrance();
    let mut lines: Vec<Line> = Vec::new();
    // Get view port and visible tile area
    let view = *world.resource::<ViewPort>();
    let map_inner = compute_map_inner(terminal_area);
    for y in view.1..(view.1 + map_inner.height as i32).min(map.height as i32) {
        let mut spans: Vec<Span> = Vec::new();
        for x in view.0..(view.0 + map_inner.width as i32).min(map.width as i32) {
            let ch: char = if let Some(glyph) = entity_glyphs.get(&(x as i32, y as i32)) {
                *glyph
            } else if let Some(tile) = map.get(x as usize, y as usize) {
                tile.glyph
            } else {
                ' '
            };
            let style: Style = if selected.0 == Some((x as i32, y as i32)) {
                Style::new().fg(Color::Black).bg(Color::LightRed)
            } else if cursor.0 == Some((x as i32, y as i32)) {
                Style::new().fg(Color::Black).bg(Color::Yellow)
            } else {
                Style::default()
            };
            spans.push(Span::styled(ch.to_string(), style));
        }
        lines.push(Line::from(spans));
    }
    // Map
    frame.render_widget(Paragraph::new(Text::from(lines)), inner_one_layout[0]);
    // Inspect panel: prefer error message, then tile info, then empty.
    let observed = selected.0.or(cursor.0);
    let error_msg = world.resource::<ErrorMessage>().msg.clone();

    let (obs_text, obs_style) = if let Some(msg) = error_msg {
        (msg, Style::new().fg(Color::Red))
    } else {
        let text = match observed {
            Some((x, y)) => {
                let tile_line = match map.get(x as usize, y as usize) {
                    Some(tile) => format!("Tile:    {} '{}'", tile.kind.name(), tile.glyph),
                    None => "Tile:    -".to_string(),
                };
                let pos_line = format!("Pos:     ({x}, {y})");
                let entity_line = match entity_glyphs.get(&(x, y)) {
                    Some(glyph) => format!("Entity:  '{glyph}'"),
                    None => "Entity:  none".to_string(),
                };
                format!("{tile_line}\n{pos_line}\n\n{entity_line}")
            }
            None => String::new(),
        };
        (text, Style::default())
    };

    let obs_block = Block::default().title("Inspect").borders(Borders::ALL);
    frame.render_widget(
        Paragraph::new(obs_text).style(obs_style).block(obs_block),
        side_layout[0],
    );
    // Return button always at [0]
    frame.render_widget(
        Paragraph::new("Return to Entrance")
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL)),
        side_bottom[0],
    );
    // Dig button always at [1]
    frame.render_widget(
        Paragraph::new("Dig")
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL)),
        side_bottom[1],
    );
    // Move button at [2], only when core/entrance selected or already in move mode
    if selected_is_core || selected_is_entrance || *world.resource::<GameMode>() == GameMode::Move {
        let mode: &GameMode = world.resource::<GameMode>();
        let btn_label = if selected_is_entrance { "Move Entrance" } else { "Move Core" };
        let move_btn = Paragraph::new(btn_label)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL))
            .style(if *mode == GameMode::Move {
                Style::new().fg(Color::Yellow)
            } else {
                Style::default()
            });
        frame.render_widget(move_btn, side_bottom[2]);
    }
    // ** Inner block 2 (Status/timer/resources) **
    // Render outer status block
    let status_block = Block::default().title("Status").borders(Borders::ALL);
    // Inner layout layout
    let inner_two = status_block.inner(outer[1]);
    // Render inside
    frame.render_widget(status_block, outer[1]);
    let inner_two_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(inner_two);
    // Create time counter
    let clock: &GameClock = world.resource::<GameClock>();
    let clock_text: String = format!(
        "Press Q to end,   Day: {} Tick: {}/{}",
        clock.day, clock.tick, clock.ticks_per_day
    );
    // Render Clock
    frame.render_widget(Paragraph::new(clock_text), inner_two_layout[0]);
    // Health/Mana query
    let (core_health, core_max_health, core_mana, core_max_mana) = {
        let mut core_query = world.query::<(&Health, &Mana)>();
        core_query
            .iter(&*world)
            .next()
            .map(|(health, mana)| (health.current, health.max, mana.current, mana.max))
            .unwrap_or((0, 1, 0, 1))
    };
    let health_ratio = if core_max_health > 0 {
        core_health as f64 / core_max_health as f64
    } else {
        0.0
    };
    let mana_ratio = if core_max_mana > 0 {
        core_mana as f64 / core_max_mana as f64
    } else {
        0.0
    };
    // Health gauge
    let health_gauge = Gauge::default()
        .block(Block::bordered().title("Core Health"))
        .gauge_style(Style::new().fg(Color::Red).bg(Color::Black))
        .label(Span::styled(
            format!("{}/{}", core_health, core_max_health),
            Style::new().fg(Color::Black).bg(Color::Red),
        ))
        .ratio(health_ratio);
    // Mana gauge
    let mana_color = Color::Rgb(0, 180, 255);
    let mana_gauge = Gauge::default()
        .block(Block::bordered().title("Core Mana"))
        .gauge_style(Style::new().fg(mana_color).bg(Color::Black))
        .label(Span::styled(
            format!("{}/{}", core_mana, core_max_mana),
            Style::new().fg(Color::Black).bg(mana_color),
        ))
        .ratio(mana_ratio);
    // Health/Mana Gauges
    frame.render_widget(health_gauge, inner_two_layout[1]);
    frame.render_widget(mana_gauge, inner_two_layout[2]);
}

pub fn get_bt_layout(terminal_area: Rect, first_blk: u64) -> Rect {
    let game_area = Rect::new(
        terminal_area.x + terminal_area.width.saturating_sub(80) / 2,
        terminal_area.y + terminal_area.height.saturating_sub(23) / 2,
        80.min(terminal_area.width),
        23.min(terminal_area.height),
    );
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(23), Constraint::Length(10)])
        .split(game_area);
    let inner_one = Block::default().borders(Borders::ALL).inner(outer[0]);
    let inner_one_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(14), Constraint::Min(0)])
        .split(inner_one);
    let side_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(inner_one_layout[1]);
    if first_blk == 0 {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(33), Constraint::Percentage(33), Constraint::Percentage(33)])
            .split(side_layout[1])[0]
    } else if first_blk == 1 {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(33), Constraint::Percentage(33), Constraint::Percentage(33)])
            .split(side_layout[1])[1]
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(33), Constraint::Percentage(33), Constraint::Percentage(33)])
            .split(side_layout[1])[2]
    }
}
