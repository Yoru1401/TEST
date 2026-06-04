use crate::game::{setup_playground, GameState};
use crate::prelude::*;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Playground".into(),
                ..default()
            }),
            ..default()
        }));

        app.init_state::<GameState>();

        // Register reusable library plugins
        app.add_plugins((
            PhysicsPlugin { playing_state: GameState::Playing },
            InputPlugin,
            PlayerPlugin { playing_state: GameState::Playing },
            CameraPlugin { playing_state: GameState::Playing },
        ));

        // Register custom core game plugins
        app.add_plugins((
            crate::game::ui::CustomUIPlugin,
        ));

        app.add_systems(OnEnter(GameState::Playing), setup_playground);
    }
}
