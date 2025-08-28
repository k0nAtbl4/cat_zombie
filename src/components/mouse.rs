use std::default;

use bevy::prelude::*;

#[derive(Component)]
pub struct Mouse;


#[derive(Component, PartialEq, Eq)]

pub struct Health(i32);


#[derive(Debug,Default,Component,PartialEq,Eq)]
pub enum MouseState{
    #[default]
    Idle,
    Walking,
    Runing,
    Scary,
}
