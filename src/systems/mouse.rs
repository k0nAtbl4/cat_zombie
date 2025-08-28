use bevy::{input::keyboard, prelude::*};

use crate::components::{mouse::Mouse, player::Direction};

pub fn mouse_movement(
    input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &Direction), With<Mouse>>,
    time: Res<Time>,
) {
    if let Ok((mut transform, looking_direction)) = query.single_mut() {
        let current_direction = Vec2::ZERO;
    }
}
