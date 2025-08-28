use crate::{
    components::{
        player::{Direction, Player},
        player_animation::{AnimationData, AnimationState},
    },
    resources::{self, player_animation::AnimationEvent},
};
use bevy::prelude::*;

use resources::sound::MySound;

const PLAYER_SPEED: f32 = 500.0;

pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<
        (
            &mut Transform,
            &mut Direction,
            &mut AnimationState,
            &mut Sprite,
            &Player,
            &mut AnimationData,
        ),
        With<Player>,
    >,
    time: Res<Time>,
    mut events: EventWriter<AnimationEvent>,
) {
    if let Ok((
        mut transform,
        mut looking_direction,
        mut animation_state,
        mut sprite,
        player,
        mut animation_data,
    )) = query.single_mut()
    {
        let mut direction = Vec3::ZERO;

        let mut is_moving = false;

        if keyboard_input.pressed(KeyCode::KeyW) {
            direction.y += 1.0;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::KeyS) {
            direction.y -= 1.0;
            is_moving = true;
        }
        if keyboard_input.pressed(KeyCode::KeyA) {
            direction.x -= 1.0;
            is_moving = true;
            *looking_direction = Direction::Left;
        }
        if keyboard_input.pressed(KeyCode::KeyD) {
            direction.x += 1.0;
            is_moving = true;
            *looking_direction = Direction::Right;
        }

        if direction.length() > 0.0 {
            direction = direction.normalize();
        }
        // Обновляем состояние анимации
        *animation_state = if is_moving {
            AnimationState::Walking
        } else {
            AnimationState::Idle
        };

        if is_moving && !animation_data.is_moving {
            events.write(AnimationEvent::StartedMoving);
            animation_data.is_moving = true;
        } else if !is_moving && animation_data.is_moving {
            events.write(AnimationEvent::StoppedMoving);
            animation_data.is_moving = false;
        }

        if *looking_direction == Direction::Left {
            sprite.flip_x = true;
        } else {
            sprite.flip_x = false;
        }

        transform.translation += direction * PLAYER_SPEED * time.delta_secs();
    }
}

pub fn play_sound_on_space(
    input: Res<ButtonInput<KeyCode>>,
    audio: Res<MySound>,
    mut commands: Commands,
) {
    if input.just_pressed(KeyCode::Space) {
        commands.spawn(AudioPlayer::new(audio.sound.clone()));
    }
}
