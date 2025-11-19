use bevy::prelude::*;
use crate::components::Velocity;

pub fn player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Velocity, With<crate::components::Player>>,
) {
    if let Ok(mut vel) = query.get_single_mut() {
        vel.x = 0.0;
        if keyboard.pressed(KeyCode::ArrowLeft) {
            vel.x = -200.0;
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            vel.x = 200.0;
        }
        if keyboard.just_pressed(KeyCode::ArrowUp) {
            vel.y = 350.0;
        }
    }
}
