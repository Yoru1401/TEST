use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraMarker;

#[derive(Component, Clone, Debug)]
pub struct MainCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub distance: f32,
    pub target_distance: f32,
}

impl Default for MainCamera {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            target_yaw: 0.0,
            target_pitch: 0.0,
            distance: 10.0,
            target_distance: 10.0,
        }
    }
}
