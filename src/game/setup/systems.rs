use crate::prelude::*;

#[derive(Component)]
pub struct GameWorldSpawned;

pub fn setup_playground(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    spawned_query: Query<Entity, With<GameWorldSpawned>>,
    player_input_map: Res<PlayerInputMap>,
) {
    if spawned_query.iter().next().is_some() {
        return;
    }

    let concrete = PhysicsMaterial::concrete();
    let player_pos = Vec3::new(12.0, 5.0, 8.0);

    // Spawn player (Custom Rigidbody with character controller)
    let mut player_cmd = commands.spawn((
        Name::new("Player"),
        PlayerMarker,
        GameWorldSpawned,
        RigidBody::Kinematic,
        Collider::sphere(0.5),
        Mesh3d(meshes.add(Sphere::new(0.5))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(Color::srgb(0.9, 0.2, 0.2)))),
        Transform::from_translation(player_pos),
        Visibility::Visible,
    ));
    player_cmd.insert((
        CustomPositionIntegration,
        PhysicsBody::Custom,
        FloatingSpring::default(),
        GroundState::default(),
        Contacts::default(),
        Forces::default(),
        Mass(1.0),
        PreviousPosition(player_pos),
        CrouchedState::default(),
    ));
    player_cmd.insert(player_input_map.0.clone());
    player_cmd.insert(GlobalAction::input_map());
    player_cmd.insert(ActionState::<BasePlayerAction>::default());
    player_cmd.insert(ActionState::<GlobalAction>::default());

    // Spawn camera
    commands.spawn((
        Name::new("GameCamera"),
        CameraMarker,
        GameWorldSpawned,
        CameraAction::input_map(),
        ActionState::<CameraAction>::default(),
        Camera3d::default(),
        Transform::from_xyz(0.0, 15.0, 20.0).looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Y),
        MainCamera::default(),
    ));

    // Spawn environment (Static Rigidbodies)
    let ground_mat = materials.add(StandardMaterial::from_color(Color::srgb(0.2, 0.3, 0.2)));
    let wall_mat = materials.add(StandardMaterial::from_color(Color::srgb(0.2, 0.1, 0.3)));
    let ramp_mat = materials.add(StandardMaterial::from_color(Color::srgb(0.3, 0.3, 0.4)));

    // Ground
    commands.spawn((
        Name::new("Ground"),
        GameWorldSpawned,
        RigidBody::Kinematic,
        CustomPositionIntegration,
        PhysicsBody::Static,
        Collider::cuboid(50.0, 0.5, 50.0),
        concrete,
        Contacts::default(),
        Mesh3d(meshes.add(Cuboid::new(50.0, 0.5, 50.0))),
        MeshMaterial3d(ground_mat),
        Transform::from_xyz(0.0, -0.25, 0.0),
    ));

    // Stairs
    for i in 0..10 {
        let y = 5.0 - (i as f32 * 0.5);
        commands.spawn((
            Name::new(format!("ZoneA_Stair_Step{i}")),
            GameWorldSpawned,
            RigidBody::Kinematic,
            CustomPositionIntegration,
            PhysicsBody::Static,
            Collider::cuboid(3.0, y, 3.0),
            concrete,
            Contacts::default(),
            Mesh3d(meshes.add(Cuboid::new(3.0, y, 3.0))),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(-12.0 + (i as f32 * 3.0), y / 2.0, -12.0),
        ));
    }

    // Ramps
    for i in 0..10 {
        let angle = -0.1 - (i as f32 * 0.1);
        let y = 0.5 + (i as f32 * 0.5);
        commands.spawn((
            Name::new(format!("ZoneB_Ramp{i}")),
            GameWorldSpawned,
            RigidBody::Kinematic,
            CustomPositionIntegration,
            PhysicsBody::Static,
            Collider::cuboid(3.0, 0.2, 8.0),
            concrete,
            Contacts::default(),
            Mesh3d(meshes.add(Cuboid::new(3.0, 0.2, 8.0))),
            MeshMaterial3d(ramp_mat.clone()),
            Transform::from_xyz(-12.0 + (i as f32 * 3.0), y, 8.0)
                .with_rotation(Quat::from_rotation_x(angle)),
        ));
    }

    // Wall for wallrunning
    commands.spawn((
        Name::new("ZoneC Wall"),
        GameWorldSpawned,
        RigidBody::Kinematic,
        CustomPositionIntegration,
        PhysicsBody::Static,
        Collider::cuboid(0.1, 50.0, 50.0),
        concrete,
        Contacts::default(),
        Mesh3d(meshes.add(Cuboid::new(0.1, 50.0, 50.0))),
        MeshMaterial3d(wall_mat),
        Transform::from_xyz(-15.0, 25.0, 0.0),
    ));

    // Light
    commands.spawn((
        Name::new("Directional Light"),
        GameWorldSpawned,
        DirectionalLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 20.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
