use bevy::prelude::*;
use crate::entities::spawn_player;
use crate::systems::{player_input, player_movement};
use crate::systems::movement_system::PhysicsConfig;
use crate::states::AppState;
use crate::components::Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PhysicsConfig::default())
           .add_systems(OnEnter(AppState::Playing), spawn_player)
           .add_systems(Update, (player_input, player_movement).run_if(in_state(AppState::Playing)))
           .add_systems(OnExit(AppState::Playing), despawn_player);
    }
}

fn despawn_player(
    mut commands: Commands,
    query: Query<Entity, With<Player>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
