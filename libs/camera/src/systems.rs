use bevy::prelude::*;
use bevy::input::mouse::MouseWheel;
use avian3d::prelude::*;
use input::{CameraAction, ActionState};
use player::PlayerMarker;
use crate::components::{CameraMarker, MainCamera};

const LOOK_SENSITIVITY: f32 = 2.0;
const CAM_HEIGHT: f32 = 2.0;
const CAM_COLLISION_RADIUS: f32 = 0.3;

pub fn update_camera(
    time: Res<Time>,
    mut scroll_evr: MessageReader<MouseWheel>,
    player_query: Query<(Entity, &Transform), With<PlayerMarker>>,
    mut camera_query: Query<(
        &mut Transform,
        &mut MainCamera,
        &ActionState<CameraAction>,
    ), (With<CameraMarker>, Without<PlayerMarker>)>,
    spatial: SpatialQuery,
) {
    let Ok((player_entity, player_transform)) = player_query.single() else {
        return;
    };
    let Ok((mut cam_transform, mut camera, action)) = camera_query.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    // 1. Handle Zoom
    let mut scroll = 0.0;
    for ev in scroll_evr.read() {
        scroll += ev.y;
    }
    if action.pressed(&CameraAction::ZoomIn) {
        scroll += 3.0 * dt;
    }
    if action.pressed(&CameraAction::ZoomOut) {
        scroll -= 3.0 * dt;
    }
    camera.target_distance = (camera.target_distance - scroll * 1.5).clamp(1.5, 20.0);
    camera.distance = camera.distance + (camera.target_distance - camera.distance) * 10.0 * dt;

    // 2. Handle Rotation (Pitch/Yaw)
    let look_input = action.axis_pair(&CameraAction::Look);
    if look_input.x.abs() > 0.01 || look_input.y.abs() > 0.01 {
        camera.target_yaw -= look_input.x * LOOK_SENSITIVITY * dt;
        camera.target_pitch -= look_input.y * LOOK_SENSITIVITY * dt;
        camera.target_pitch = camera.target_pitch.clamp(-1.2, 1.2);
    }
    
    camera.yaw = camera.yaw + (camera.target_yaw - camera.yaw) * 15.0 * dt;
    camera.pitch = camera.pitch + (camera.target_pitch - camera.pitch) * 15.0 * dt;

    let rotation = Quat::from_euler(EulerRot::YXZ, camera.yaw, camera.pitch, 0.0);
    cam_transform.rotation = rotation;

    // 3. Orbit Calculation & Collision Raycast
    let forward = cam_transform.forward();
    let desired_pos = player_transform.translation + Vec3::Y * CAM_HEIGHT - forward * camera.distance;

    let ray_dir = desired_pos - player_transform.translation;
    let ray_dist = ray_dir.length();

    if ray_dist > 0.001 {
        let filter = SpatialQueryFilter::from_excluded_entities([player_entity]);
        let dir_normalized = ray_dir / ray_dist;
        let dir3 = Dir3::new(dir_normalized).unwrap_or(Dir3::Y);

        if let Some(hit) = spatial.cast_shape(
            &Collider::sphere(CAM_COLLISION_RADIUS),
            player_transform.translation,
            Quat::IDENTITY,
            dir3,
            &ShapeCastConfig {
                max_distance: ray_dist,
                ..default()
            },
            &filter,
        ) {
            let safe_dist = (hit.distance - CAM_COLLISION_RADIUS).max(1.0);
            cam_transform.translation = player_transform.translation + dir_normalized * safe_dist;
        } else {
            cam_transform.translation = desired_pos;
        }
    } else {
        cam_transform.translation = desired_pos;
    }
}

pub fn hide_player_model_when_close(
    camera_query: Query<&Transform, With<CameraMarker>>,
    mut player_query: Query<(&Transform, &mut Visibility), With<PlayerMarker>>,
) {
    let Ok(cam_transform) = camera_query.single() else {
        return;
    };
    let Ok((player_transform, mut visibility)) = player_query.single_mut() else {
        return;
    };

    let dist = cam_transform.translation.distance(player_transform.translation);
    if dist < 2.0 {
        if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
        }
    } else {
        if *visibility != Visibility::Visible {
            *visibility = Visibility::Visible;
        }
    }
}
