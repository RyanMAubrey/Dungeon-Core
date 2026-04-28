use bevy_ecs::prelude::*;
use crate::components::{EntityType, Health, Mana};
use crate::resources::{ErrorMessage, GameClock};

pub fn tick_clock(mut clock: ResMut<GameClock>) {
    // Iterate clock 
    clock.tick += 1;
    // Reset on new day and iterate day
    if clock.tick >= clock.ticks_per_day {
        clock.tick = 0;
        clock.day += 1;
    }
}

pub fn regen_core(mut query: Query<(&EntityType, &mut Health, &mut Mana)>) {
    for (entity_type, mut health, mut mana) in &mut query {
        if *entity_type == EntityType::Core {
            health.tick_regen();
            mana.tick_regen();
        }
    }
}

pub fn expire_message(clock: Res<GameClock>, mut error: ResMut<ErrorMessage>) {
    let abs_tick = clock.day as u64 * clock.ticks_per_day + clock.tick;
    if error.msg.is_some() && abs_tick >= error.expires_at {
        error.msg = None;
    }
}