use bevy::prelude::*;
use avian3d::prelude::{PhysicsPlugins, ContactGraph, PhysicsSystems};
use crate::components::*;

pub struct PhysicsPlugin<S: States> {
    pub playing_state: S,
}

impl<S: States> Plugin for PhysicsPlugin<S> {
    fn build(&self, app: &mut App) {
        app.add_plugins(PhysicsPlugins::default());
        app.add_systems(
            PreUpdate,
            clear_forces.run_if(in_state(self.playing_state.clone())),
        );
        app.add_systems(
            Update,
            apply_forces_templates.run_if(in_state(self.playing_state.clone())),
        );
        app.add_systems(
            PostUpdate,
            (
                integrate_velocity,
                resolve_collisions,
            ).chain().after(PhysicsSystems::StepSimulation).run_if(in_state(self.playing_state.clone())),
        );
    }
}

pub fn clear_forces(
    mut query: Query<(&mut Forces, Option<&mut Contacts>)>,
) {
    for (mut forces, mut contacts_opt) in query.iter_mut() {
        forces.clear();
        if let Some(contacts) = contacts_opt.as_mut() {
            contacts.clear();
        }
    }
}

pub fn apply_forces_templates(
    mut query: Query<(&PhysicsBody, &mut Forces, Option<&Mass>, &Transform, Option<&PreviousPosition>)>,
    time: Res<Time>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    for (body, mut forces, mass_opt, transform, prev_pos_opt) in query.iter_mut() {
        if *body == PhysicsBody::Dynamic {
            let mass = mass_opt.map_or(1.0, |m| m.0);
            
            // Gravity: F_g = m * g
            forces.add(Vec3::NEG_Y * 30.0 * mass);

            // Drag: F_d = -v * drag_coeff * speed
            if let Some(prev_pos) = prev_pos_opt {
                let vel = if prev_pos.0 == Vec3::ZERO {
                    Vec3::ZERO
                } else {
                    (transform.translation - prev_pos.0) / dt
                };
                let speed = vel.length();
                forces.add(-vel * 0.05 * speed);
            }
        }
    }
}

pub fn integrate_velocity(
    time: Res<Time>,
    mut query: Query<(
        &PhysicsBody,
        &mut Transform,
        &mut Forces,
        Option<&Mass>,
        Option<&mut PreviousPosition>,
    )>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    for (body, mut transform, mut forces, mass_opt, mut prev_pos_opt) in query.iter_mut() {
        if *body == PhysicsBody::Static {
            forces.clear();
            continue;
        }
        let mass = mass_opt.map_or(1.0, |m| m.0).max(1e-4);
        let accel = forces.sum() / mass;

        if let Some(ref mut prev_pos) = prev_pos_opt {
            if prev_pos.0 == Vec3::ZERO && transform.translation != Vec3::ZERO {
                prev_pos.0 = transform.translation;
            }
            let current_pos = transform.translation;
            let displacement = (current_pos - prev_pos.0) + accel * dt * dt;
            prev_pos.0 = current_pos;
            transform.translation += displacement;
        } else {
            transform.translation += accel * dt * dt;
        }

        forces.clear();
    }
}

pub fn resolve_collisions(
    time: Res<Time>,
    contact_graph: Res<ContactGraph>,
    mut query: Query<(
        Entity,
        &PhysicsBody,
        &mut Transform,
        Option<&Mass>,
        Option<&PhysicsMaterial>,
        Option<&mut PreviousPosition>,
        Option<&mut Contacts>,
    )>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    // 1. Populate Contacts from ContactGraph
    for pair in contact_graph.iter_active_touching() {
        let entity_a = pair.body1.unwrap_or(pair.collider1);
        let entity_b = pair.body2.unwrap_or(pair.collider2);

        for manifold in &pair.manifolds {
            let normal = -manifold.normal; // from B to A
            for point in &manifold.points {
                if let Ok((_, _, _, _, _, _, Some(mut contacts_a))) = query.get_mut(entity_a) {
                    contacts_a.add(entity_b, normal, point.point, point.penetration, true);
                }
                if let Ok((_, _, _, _, _, _, Some(mut contacts_b))) = query.get_mut(entity_b) {
                    contacts_b.add(entity_a, -normal, point.point, point.penetration, true);
                }
            }
        }
    }

    // 2. Resolve all contacts per non-static entity
    let mut entities_to_resolve = Vec::new();
    for (entity, body, _, _, _, _, contacts_opt) in query.iter() {
        if *body != PhysicsBody::Static && contacts_opt.is_some() {
            entities_to_resolve.push(entity);
        }
    }

    for entity_a in entities_to_resolve {
        let contacts_list = if let Ok((_, _, _, _, _, _, Some(contacts))) = query.get(entity_a) {
            contacts.0.clone()
        } else {
            continue;
        };

        for contact in contacts_list {
            let entity_b = contact.entity;
            if let Ok([mut a, b]) = query.get_many_mut([entity_a, entity_b]) {
                let body_a = *a.1;
                let body_b = *b.1;

                let mass_a = a.3.map_or(1.0, |m| m.0).max(1e-4);
                let mass_b = b.3.map_or(1.0, |m| m.0).max(1e-4);

                let inv_m1 = match body_a {
                    PhysicsBody::Static => 0.0,
                    _ => 1.0 / mass_a,
                };
                let inv_m2 = match body_b {
                    PhysicsBody::Static => 0.0,
                    _ => 1.0 / mass_b,
                };

                let inv_m_sum = inv_m1 + inv_m2;
                if inv_m_sum <= 0.0 {
                    continue;
                }

                let normal = contact.normal;
                let pen = contact.penetration;

                // 1. Depenetration (if enabled and penetrating)
                if contact.depenetrate && pen > 0.0 {
                    let pen_resolution = normal * (pen / inv_m_sum);
                    if body_a != PhysicsBody::Static {
                        a.2.translation += pen_resolution * inv_m1;
                        if let Some(prev) = a.5.as_mut() {
                            prev.0 += pen_resolution * inv_m1;
                        }
                    }
                }

                // 2. Restitution and Friction
                let prev_pos_a = a.5.as_ref().map_or(a.2.translation, |p| p.0);
                let prev_pos_b = b.5.as_ref().map_or(b.2.translation, |p| p.0);

                let vel_a = (a.2.translation - prev_pos_a) / dt;
                let vel_b = (b.2.translation - prev_pos_b) / dt;

                let rel_vel = vel_a - vel_b;
                let sep_vel = rel_vel.dot(normal);

                if sep_vel < 0.0 {
                    let rest_a = a.4.map_or(0.0, |m| m.restitution);
                    let rest_b = b.4.map_or(0.0, |m| m.restitution);
                    let restitution = rest_a.min(rest_b);

                    let impulse = (-(1.0 + restitution) * sep_vel) / inv_m_sum;
                    let impulse_vec = normal * impulse;

                    if body_a != PhysicsBody::Static {
                        if let Some(prev) = a.5.as_mut() {
                            prev.0 -= impulse_vec * inv_m1 * dt;
                        }
                    }

                    // Recompute velocity for friction
                    let prev_pos_a_post = a.5.as_ref().map_or(a.2.translation, |p| p.0);
                    let prev_pos_b_post = b.5.as_ref().map_or(b.2.translation, |p| p.0);
                    let vel_a_post = (a.2.translation - prev_pos_a_post) / dt;
                    let vel_b_post = (b.2.translation - prev_pos_b_post) / dt;
                    let rel_vel_post = vel_a_post - vel_b_post;

                    let rel_vel_tangent = rel_vel_post - rel_vel_post.dot(normal) * normal;
                    let tangent_len = rel_vel_tangent.length();
                    if tangent_len > 1e-4 {
                        let tangent = rel_vel_tangent / tangent_len;
                        let friction_imp_magnitude = -rel_vel_post.dot(tangent) / inv_m_sum;

                        let f_a = a.4.map_or(0.5, |m| m.friction);
                        let f_b = b.4.map_or(0.5, |m| m.friction);
                        let combined_friction = (f_a * f_a + f_b * f_b).sqrt();
                        let max_friction = combined_friction * impulse;
                        let friction_imp_clamped = friction_imp_magnitude.clamp(-max_friction, max_friction);
                        let friction_imp_vec = tangent * friction_imp_clamped;

                        if body_a != PhysicsBody::Static {
                            if let Some(prev) = a.5.as_mut() {
                                prev.0 -= friction_imp_vec * inv_m1 * dt;
                            }
                        }
                    }
                }
            }
        }
    }
}
