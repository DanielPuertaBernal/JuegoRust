mod states;
mod components;
mod entities;
mod systems;
mod resources;
mod plugins;

use bevy::prelude::*;
use plugins::game_plugin::GamePlugin;
use states::AppState;

fn main() {
    App::new()
        .add_plugins(
    DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Mi Juego ECS".into(),
            resolution: (500., 400.).into(),  
            resizable: false,                 
            ..default()
        }),
        ..default()
    })
)
        .init_state::<AppState>()
        .add_plugins(GamePlugin)
        .run();
}
