use bevy::prelude::*;

// Глобальный таймер для моргания
#[derive(Resource)]
pub struct BlinkTimer(pub Timer);

// События для управления анимациями
#[derive(Event)]
pub enum AnimationEvent {
    StartedMoving,
    StoppedMoving,
    TriggerBlink,
}