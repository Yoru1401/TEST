use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerMarker;

#[derive(Component, Clone, Copy, Debug)]
pub struct FloatingSpring {
    pub ride_height: f32,
    pub spring_strength: f32,
    pub spring_damper: f32,
    pub ray_length: f32,
    pub crouch_ride_height: f32,
    pub normal_ride_height: f32,
}

impl Default for FloatingSpring {
    fn default() -> Self {
        Self {
            ride_height: 1.2,
            spring_strength: 300.0,
            spring_damper: 25.0,
            ray_length: 1.4,
            crouch_ride_height: 0.6,
            normal_ride_height: 1.2,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct CrouchedState {
    pub is_crouched: bool,
}

#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub struct GroundState {
    pub is_grounded: bool,
    pub ground_normal: Vec3,
}

impl Default for GroundState {
    fn default() -> Self {
        Self {
            is_grounded: false,
            ground_normal: Vec3::Y,
        }
    }
}
