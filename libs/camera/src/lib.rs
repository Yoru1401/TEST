mod components;
mod systems;

pub use components::*;
pub use systems::*;

use bevy::prelude::*;

pub struct CameraPlugin<S: States> {
    pub playing_state: S,
}

impl<S: States> Plugin for CameraPlugin<S> {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                update_camera,
                hide_player_model_when_close,
            ).chain().run_if(in_state(self.playing_state.clone())),
        );
    }
}
