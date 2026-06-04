mod components;
mod systems;

pub use components::*;
pub use systems::*;

use bevy::prelude::*;

pub struct PlayerPlugin<S: States> {
    pub playing_state: S,
}

impl<S: States> Plugin for PlayerPlugin<S> {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                player_float,
                player_crouch,
                player_movement,
                player_jump,
            ).chain().run_if(in_state(self.playing_state.clone())),
        );
    }
}

