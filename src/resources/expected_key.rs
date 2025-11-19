use bevy::prelude::*;

#[derive(Resource, Debug)]
pub struct ExpectedKey(pub Option<KeyCode>);
