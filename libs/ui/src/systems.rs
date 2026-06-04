use bevy::prelude::*;
use univis_ui::prelude::UScreenRoot;

pub fn exit_menu(mut commands: Commands, query: Query<Entity, With<UScreenRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub fn despawn_entities_with<M: Component>(
    mut commands: Commands,
    query: Query<Entity, With<M>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
