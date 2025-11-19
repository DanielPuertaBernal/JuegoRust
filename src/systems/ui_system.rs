use bevy::prelude::*;
use crate::states::AppState;
use crate::systems::score_system::Score;

#[derive(Component)]
pub struct StartScreenUI;

#[derive(Component)]
pub struct PauseScreenUI;

#[derive(Component)]
pub struct ScoreText;

// Sistema para crear la pantalla de inicio
pub fn setup_start_screen(mut commands: Commands) {
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: Color::srgb(0.1, 0.1, 0.15).into(),
                ..default()
            },
            StartScreenUI,
        ))
        .with_children(|parent| {
            parent.spawn(TextBundle::from_section(
                "SISTEMAS DINAMICOS - JUEGO ECS",
                TextStyle {
                    font_size: 40.0,
                    color: Color::WHITE,
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(20.0)),
                ..default()
            }));

            parent.spawn(TextBundle::from_section(
                "INSTRUCCIONES:",
                TextStyle {
                    font_size: 30.0,
                    color: Color::srgb(0.8, 0.8, 0.2),
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(10.0)),
                ..default()
            }));

            parent.spawn(TextBundle::from_section(
                "* Escucha el comando de audio\n* Presiona la tecla correcta (<--,--> o / )\n* Gana puntos si aciertas, pierdes si fallas\n* ESC para pausar",
                TextStyle {
                    font_size: 20.0,
                    color: Color::srgb(0.9, 0.9, 0.9),
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(10.0)),
                ..default()
            }));

            parent.spawn(TextBundle::from_section(
                "Presiona ESPACIO para comenzar",
                TextStyle {
                    font_size: 25.0,
                    color: Color::srgb(0.2, 0.8, 0.2),
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(30.0)),
                ..default()
            }));
        });
}

// Sistema para limpiar la pantalla de inicio
pub fn cleanup_start_screen(
    mut commands: Commands,
    query: Query<Entity, With<StartScreenUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

// Sistema para crear la pantalla de pausa
pub fn setup_pause_screen(mut commands: Commands) {
    commands
        .spawn((
            NodeBundle {
                style: Style {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                background_color: Color::srgba(0.0, 0.0, 0.0, 0.8).into(),
                ..default()
            },
            PauseScreenUI,
        ))
        .with_children(|parent| {
            parent.spawn(TextBundle::from_section(
                "JUEGO PAUSADO",
                TextStyle {
                    font_size: 50.0,
                    color: Color::WHITE,
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(20.0)),
                ..default()
            }));

            parent.spawn(TextBundle::from_section(
                "ESPACIO - Continuar\nQ - Salir al menu",
                TextStyle {
                    font_size: 30.0,
                    color: Color::srgb(0.8, 0.8, 0.8),
                    ..default()
                },
            ).with_style(Style {
                margin: UiRect::all(Val::Px(10.0)),
                ..default()
            }));
        });
}

// Sistema para limpiar la pantalla de pausa
pub fn cleanup_pause_screen(
    mut commands: Commands,
    query: Query<Entity, With<PauseScreenUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

// Sistema para crear el HUD del juego (+)
pub fn setup_game_hud(mut commands: Commands) {
    commands
        .spawn(NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(10.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_section(
                    "Puntuacion: 0",
                    TextStyle {
                        font_size: 30.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ),
                ScoreText,
            ));
        });
}

// Sistema para actualizar el texto de puntuación
pub fn update_score_text(
    score: Res<Score>,
    mut query: Query<&mut Text, With<ScoreText>>,
) {
    if score.is_changed() {
        for mut text in query.iter_mut() {
            text.sections[0].value = format!("Puntuacion: {}", score.value);
        }
    }
}

// Sistema para limpiar el HUD del juego
pub fn cleanup_game_hud(
    mut commands: Commands,
    query: Query<Entity, With<ScoreText>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

// Sistema para manejar input en pausa
pub fn handle_pause_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyQ) {
        next_state.set(AppState::Start);
    }
}
