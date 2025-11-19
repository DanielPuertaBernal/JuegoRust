use bevy::prelude::*;
use crate::systems::score_system::evaluate_input;
use crate::systems::score_system::Score;
use crate::states::AppState;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Score::default())
           .add_systems(Update, evaluate_input.run_if(in_state(AppState::Playing)))
           .add_systems(OnEnter(AppState::Start), reset_score);
    }
}

fn reset_score(mut score: ResMut<Score>) {
    score.value = 0;
}
