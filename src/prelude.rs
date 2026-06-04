pub use bevy::prelude::*;
pub use bevy::color::Color;
pub use leafwing_input_manager::prelude::*;

// Specific avian3d exports to avoid name collisions (like Forces and Mass)
pub use avian3d::prelude::{
    Collider, RigidBody, SpatialQuery, ShapeCastConfig, MoveAndSlide, MoveAndSlideConfig,
    CustomPositionIntegration, PhysicsPlugins,
};

// Local libraries
pub use physics::*;
pub use input::*;
pub use ui::*;
pub use player::*;
pub use camera::*;

