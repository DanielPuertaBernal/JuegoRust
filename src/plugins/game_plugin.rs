use bevy::prelude::*;
use crate::states::AppState;
use crate::plugins::{PlayerPlugin, GameAudioPlugin, ScorePlugin};
use crate::resources::ExpectedKey;
use crate::systems::{
    setup_start_screen, cleanup_start_screen,
    setup_pause_screen, cleanup_pause_screen,
    setup_game_hud, cleanup_game_hud, update_score_text,
    handle_pause_input
};



pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ExpectedKey(None)) 

            .add_plugins(PlayerPlugin)
            .add_plugins(GameAudioPlugin)
            .add_plugins(ScorePlugin)
            .add_systems(Startup, setup_camera)
            .add_systems(Update, handle_state_changes)
            
            // Sistemas para el estado Start
            .add_systems(OnEnter(AppState::Start), setup_start_screen)
            .add_systems(OnExit(AppState::Start), cleanup_start_screen)
            
            // Sistemas para el estado Playing
            .add_systems(OnEnter(AppState::Playing), setup_game_hud)
            .add_systems(Update, update_score_text.run_if(in_state(AppState::Playing)))
            .add_systems(OnExit(AppState::Playing), cleanup_game_hud)
            
            // Sistemas para el estado Paused
            .add_systems(OnEnter(AppState::Paused), setup_pause_screen)
            .add_systems(Update, handle_pause_input.run_if(in_state(AppState::Paused)))
            .add_systems(OnExit(AppState::Paused), cleanup_pause_screen);
            
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}

fn handle_state_changes(
    keyboard: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    match state.get() {
        AppState::Start => {
            if keyboard.just_pressed(KeyCode::Space) {
                next_state.set(AppState::Playing);
            }
        }
        AppState::Playing => {
            if keyboard.just_pressed(KeyCode::Escape) {
                next_state.set(AppState::Paused);
            }
        }
        AppState::Paused => {
            if keyboard.just_pressed(KeyCode::Space) {
                next_state.set(AppState::Playing);
            }
        }
    }
}
