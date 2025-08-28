use std::default;

use bevy::prelude::*;

pub struct StartEnd {
    pub first: usize,
    pub last: usize,
}

#[derive(Component)]
pub struct AnimationIndices {
    pub idle: StartEnd,    // first, last для idle
    pub walking: StartEnd, // first, last для walking
}



#[derive(Component, Debug)]
pub struct AnimationTimer{
    pub frame_timer: Timer,
    pub pause_timer: Timer,
    pub is_in_pause: bool,
}

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum AnimationStateFMT {
    #[default]
    Idle,
    Walking,
    Blinking,
}
#[derive(Component,Clone,Eq,Debug,Default,PartialEq)]
pub enum AnimationState {
    #[default]
    Idle,
    Walking,
}
// Данные анимации для каждого персонажа
#[derive(Component)]
pub struct AnimationData {
    pub walking_frames: Vec<usize>,
    pub blinking_frames: Vec<usize>,
    pub current_frame: usize,
    pub frame_timer: Timer,
    pub is_moving: bool,
}

// Маркер для сущностей, которые нужно очищать при смене состояния
#[derive(Component)]
pub struct AnimationCleanup;