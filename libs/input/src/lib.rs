use bevy::prelude::*;
pub use leafwing_input_manager::prelude::*;

#[derive(Actionlike, Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect)]
pub enum BasePlayerAction {
    #[actionlike(DualAxis)]
    Move,
    Jump,
    Crouch,
}

impl BasePlayerAction {
    pub fn input_map() -> InputMap<Self> {
        let mut map = InputMap::default();
        map.insert(Self::Jump, KeyCode::Space);
        map.insert(Self::Jump, GamepadButton::South);
        map.insert(Self::Crouch, KeyCode::ControlLeft);
        map.insert(Self::Crouch, KeyCode::KeyC);
        map.insert(Self::Crouch, GamepadButton::East);
        map.insert_dual_axis(Self::Move, VirtualDPad::wasd());
        map.insert_dual_axis(Self::Move, GamepadStick::LEFT.with_circle_deadzone(0.1));
        map
    }
}

#[derive(Actionlike, Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect)]
pub enum CameraAction {
    #[actionlike(DualAxis)]
    Look,
    ZoomIn,
    ZoomOut,
}

impl CameraAction {
    pub fn input_map() -> InputMap<Self> {
        let mut map = InputMap::default();
        map.insert_dual_axis(Self::Look, MouseMove::default());
        map.insert_dual_axis(Self::Look, GamepadStick::RIGHT.inverted_y());
        map.insert(Self::ZoomIn, KeyCode::KeyI);
        map.insert(Self::ZoomOut, KeyCode::KeyO);
        map
    }
}

#[derive(Actionlike, Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect)]
pub enum GlobalAction {
    Pause,
}

impl GlobalAction {
    pub fn input_map() -> InputMap<Self> {
        let mut map = InputMap::default();
        map.insert(Self::Pause, KeyCode::Escape);
        map.insert(Self::Pause, KeyCode::KeyP);
        map.insert(Self::Pause, GamepadButton::Start);
        map
    }
}

#[derive(Resource, Clone, Debug)]
pub struct PlayerInputMap(pub InputMap<BasePlayerAction>);

#[derive(Resource, Default, Debug)]
pub struct RebindingState {
    pub action: Option<BasePlayerAction>,
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            InputManagerPlugin::<BasePlayerAction>::default(),
            InputManagerPlugin::<CameraAction>::default(),
            InputManagerPlugin::<GlobalAction>::default(),
        ));
        app.insert_resource(PlayerInputMap(BasePlayerAction::input_map()));
        app.init_resource::<RebindingState>();
    }
}


