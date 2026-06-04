use crate::components::{CrouchedState, FloatingSpring, GroundState, PlayerMarker};
use avian3d::prelude::{Collider, ShapeCastConfig, SpatialQuery, SpatialQueryFilter};
use bevy::prelude::*;
use input::{ActionState, BasePlayerAction};
use physics::{Contacts, Forces, PreviousPosition};

pub const MOVE_SPEED: f32 = 8.0;
pub const JUMP_FORCE: f32 = 11.0;

pub fn player_float(
    spatial_query: SpatialQuery,
    mut player_query: Query<
        (
            Entity,
            &Transform,
            &PreviousPosition,
            &mut Forces,
            &mut GroundState,
            &FloatingSpring,
            &mut Contacts,
        ),
        With<PlayerMarker>,
    >,
    time: Res<Time>,
) {
    let Ok((entity, transform, prev_pos, mut forces, mut ground_state, spring, mut contacts)) =
        player_query.single_mut()
    else {
        return;
    };

    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    let filter = SpatialQueryFilter::from_excluded_entities([entity]);

    // Shape cast downward using the player's sphere collider shape (radius 0.5)
    let hit = spatial_query.cast_shape(
        &Collider::sphere(0.5),
        transform.translation,
        Quat::IDENTITY,
        Dir3::NEG_Y,
        &ShapeCastConfig {
            max_distance: spring.ride_height + 0.2,
            ..default()
        },
        &filter,
    );

    // Always apply gravity since player is PhysicsBody::Custom
    forces.add(Vec3::NEG_Y * 30.0);

    if let Some(shape_hit) = hit {
        let distance = shape_hit.distance;
        let ground_threshold = spring.ride_height + 0.1;
        ground_state.is_grounded = distance <= ground_threshold;
        ground_state.ground_normal = shape_hit.normal2;

        let compression = spring.ride_height - distance;

        let vel = if prev_pos.0 == Vec3::ZERO {
            Vec3::ZERO
        } else {
            (transform.translation - prev_pos.0) / dt
        };

        // Spring Force: k * compression - c * vel.y (no clamp to 0, so it can pull down)
        let spring_force_mag = compression * spring.spring_strength - vel.y * spring.spring_damper;
        forces.add(Vec3::Y * spring_force_mag);

        let hit_point = transform.translation - Vec3::Y * distance;

        // Add contact for friction/restitution
        contacts.add(
            shape_hit.entity,
            shape_hit.normal2,
            hit_point,
            compression,
            false,
        );
    } else {
        ground_state.is_grounded = false;
        ground_state.ground_normal = Vec3::Y;
    }
}

pub fn player_movement(
    camera_query: Query<&Transform, With<Camera3d>>,
    mut player_query: Query<
        (
            &mut Forces,
            &Transform,
            &PreviousPosition,
            &ActionState<BasePlayerAction>,
            &CrouchedState,
        ),
        With<PlayerMarker>,
    >,
    time: Res<Time>,
) {
    let Ok(cam_transform) = camera_query.single() else {
        return;
    };
    let Ok((mut forces, transform, prev_pos, action, crouched)) = player_query.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    let vel = if prev_pos.0 == Vec3::ZERO {
        Vec3::ZERO
    } else {
        (transform.translation - prev_pos.0) / dt
    };

    // Calculate move direction relative to camera
    let move_axis = action.axis_pair(&BasePlayerAction::Move);
    let forward = -cam_transform.forward().xz().extend(0.0).xzy();
    let right = cam_transform.right().xz().extend(0.0).xzy();
    let mut move_dir = forward * -move_axis.y + right * move_axis.x;

    if move_dir.length_squared() > 1.0 {
        move_dir = move_dir.normalize();
    }

    // Speed limits: crouched movement is slower
    let max_speed = if crouched.is_crouched {
        MOVE_SPEED * 0.4
    } else {
        MOVE_SPEED
    };

    let desired_vel = move_dir * max_speed;
    let current_horizontal_vel = Vec3::new(vel.x, 0.0, vel.z);

    // Snappy horizontal acceleration
    let accel = 12.0;
    let force = (desired_vel - current_horizontal_vel) * accel;
    forces.add(force);
}

pub fn player_jump(
    mut player_query: Query<
        (&GroundState, &ActionState<BasePlayerAction>, &mut Forces),
        With<PlayerMarker>,
    >,
    time: Res<Time>,
) {
    let Ok((ground_state, action, mut forces)) = player_query.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    if action.just_pressed(&BasePlayerAction::Jump) && ground_state.is_grounded {
        let jump_force = JUMP_FORCE / dt;
        forces.add(-ground_state.ground_normal * jump_force);
    }
}

pub fn player_crouch(
    mut player_query: Query<
        (
            &ActionState<BasePlayerAction>,
            &mut CrouchedState,
            &mut FloatingSpring,
        ),
        With<PlayerMarker>,
    >,
) {
    let Ok((action, mut crouched, mut spring)) = player_query.single_mut() else {
        return;
    };

    let wants_crouch = action.pressed(&BasePlayerAction::Crouch);
    crouched.is_crouched = wants_crouch;

    let target_ride_height = if wants_crouch {
        spring.crouch_ride_height
    } else {
        spring.normal_ride_height
    };

    spring.ride_height = target_ride_height;
}
