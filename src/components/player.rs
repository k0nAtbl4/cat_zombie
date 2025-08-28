use std::default;

use bevy::prelude::*;

#[derive(Component)]
pub struct Player;


#[derive(Component, PartialEq)]
pub enum Direction {
    Right,
    Left,
}