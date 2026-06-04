mod components;
mod systems;
pub mod macros;

pub use components::*;
pub use systems::*;

pub struct UiPlugin;

impl bevy::prelude::Plugin for UiPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.add_plugins(univis_ui::prelude::UnivisUiPlugin);
    }
}
