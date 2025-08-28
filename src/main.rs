use bevy::prelude::*;


mod components;
mod systems;
mod resources;



use crate::{components::player_animation::AnimationStateFMT, resources::{player_animation::BlinkTimer, sound::setup_sound_resources}, systems::{player::{play_sound_on_space, player_movement}, player_animation::animate_sprite, setup::setup}};



fn main() {
App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .init_state::<AnimationStateFMT>()
        .insert_resource(BlinkTimer(Timer::from_seconds(2.0, TimerMode::Repeating)))
        // .add_event::<AnimationEvent>()
        .add_systems(Startup,setup_sound_resources)
        .add_systems(Startup, setup)
        .add_systems(Update, (player_movement,play_sound_on_space, animate_sprite))
        .run();
}

