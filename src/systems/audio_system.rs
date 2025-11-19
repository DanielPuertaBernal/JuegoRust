use bevy::prelude::*;
use rand::prelude::*;
use crate::resources::ExpectedKey;

#[derive(Resource)]
pub struct AudioCommands {
    pub left: Handle<AudioSource>,
    pub right: Handle<AudioSource>,
    pub jump: Handle<AudioSource>,
}

#[derive(Resource)]
pub struct AudioTimer {
    pub timer: Timer,
    pub is_playing: bool,
}

impl Default for AudioTimer {
    fn default() -> Self {
        AudioTimer {
            timer: Timer::from_seconds(3.0, TimerMode::Repeating),
            is_playing: false,
        }
    }
}

pub fn load_audio(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    let left = asset_server.load("LeftIA.ogg");
    let right = asset_server.load("rightIA.ogg");
    let jump = asset_server.load("jumpIA.ogg");

    commands.insert_resource(AudioCommands {
        left,
        right,
        jump,
    });
    
    commands.insert_resource(AudioTimer::default());
}

pub fn play_random_command(
    mut commands: Commands,
    cmds: Res<AudioCommands>,
    mut expected_key: ResMut<ExpectedKey>,
    time: Res<Time>,
    mut audio_timer: ResMut<AudioTimer>,
) {
    // Avanzar el temporizador
    audio_timer.timer.tick(time.delta());

    // Solo reproducir si el temporizador se ha completado y no hay audio reproduciéndose
    if audio_timer.timer.just_finished() && !audio_timer.is_playing {
        audio_timer.is_playing = true;
        
        let idx = rand::thread_rng().gen_range(0..3);

        match idx {
            0 => {
                *expected_key = ExpectedKey(Some(KeyCode::ArrowLeft));
                commands.spawn(AudioBundle {
                    source: cmds.left.clone(),
                    settings: PlaybackSettings::ONCE,
                });
            }
            1 => {
                *expected_key = ExpectedKey(Some(KeyCode::ArrowRight));
                commands.spawn(AudioBundle {
                    source: cmds.right.clone(),
                    settings: PlaybackSettings::ONCE,
                });
            }
            _ => {
                *expected_key = ExpectedKey(Some(KeyCode::ArrowUp));
                commands.spawn(AudioBundle {
                    source: cmds.jump.clone(),
                    settings: PlaybackSettings::ONCE,
                });
            }
        }
        
        // Marcar que el audio se está reproduciendo durante 2 segundos
        audio_timer.timer.set_duration(std::time::Duration::from_secs_f32(2.5));
        audio_timer.timer.reset();
    }
    
    // Después de que pase un tiempo, permitir reproducir de nuevo
    if audio_timer.is_playing && audio_timer.timer.elapsed_secs() > 2.0 {
        audio_timer.is_playing = false;
    }
}

