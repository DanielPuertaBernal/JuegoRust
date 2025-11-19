use bevy::prelude::*;
use crate::systems::{load_audio, play_random_command};
use crate::states::AppState;

pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_audio)
           .add_systems(Update, play_random_command.run_if(in_state(AppState::Playing)));
           
    }
}
