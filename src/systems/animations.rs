use bevy::prelude::*;

use crate::{components::player_animation::{AnimationStateFMT}, resources::player_animation::AnimationEvent};


// Обработчик анимационных событий
pub fn handle_animation_events(
    mut events: EventReader<AnimationEvent>,
    mut next_state: ResMut<NextState<AnimationStateFMT>>,
) {
    for event in events.read() {
        match event {
            AnimationEvent::StartedMoving => {
                next_state.set(AnimationStateFMT::Walking);
            }
            AnimationEvent::StoppedMoving => {
                next_state.set(AnimationStateFMT::Idle);
            }
            AnimationEvent::TriggerBlink => {
                next_state.set(AnimationStateFMT::Blinking);
            }
        }
    }
}