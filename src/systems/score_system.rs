use bevy::prelude::*;
use crate::resources::ExpectedKey;


#[derive(Resource, Default)]
pub struct Score {
    pub value: i32,
}

pub fn evaluate_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut score: ResMut<Score>,
    mut expected: ResMut<ExpectedKey>,
) {
    for pressed in keyboard.get_just_pressed() {

        if let Some(expected_key) = expected.0 {
            if *pressed == expected_key {
                score.value += 10;
                println!("Correcto, Tu Score = {}", score.value);
            } else {
                score.value -= 5;
                println!("Incorrecto, Tu Score = {}", score.value);
            }
        }

        expected.0 = None;
    }
}


