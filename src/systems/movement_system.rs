use bevy::prelude::*;
use crate::components::Velocity;

#[derive(Resource)]
pub struct PhysicsConfig {
    pub gravity: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        PhysicsConfig { gravity: -900.0 }
    }
}

pub fn player_movement(
    time: Res<Time>,
    config: Res<PhysicsConfig>,
    mut query: Query<(&mut Transform, &mut Velocity), With<crate::components::Player>>,
) {
    if let Ok((mut transform, mut vel)) = query.get_single_mut() {
        let dt = time.delta_seconds();
        vel.y += config.gravity * dt;

        transform.translation.x += vel.x * dt;
        transform.translation.y += vel.y * dt;

        // simple floor collision
        if transform.translation.y < 0.0 {
            transform.translation.y = 0.0;
            vel.y = 0.0;
        }
    }
}
