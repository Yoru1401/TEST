use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub enum PhysicsBody {
    /// Never moves. Infinite mass.
    #[default]
    Static,
    /// Automatic forces applied (gravity, drag).
    Dynamic,
    /// User-controlled. No automatic forces.
    Custom,
}

#[derive(Component, Clone, Debug, Default)]
pub struct Forces(pub Vec<Vec3>);

impl Forces {
    pub fn add(&mut self, force: Vec3) {
        self.0.push(force);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn sum(&self) -> Vec3 {
        self.0.iter().sum()
    }
}

#[derive(Component, Copy, Clone, Debug, Default, PartialEq)]
pub struct PreviousPosition(pub Vec3);


#[derive(Component, Copy, Clone, Debug)]
pub struct Mass(pub f32);

impl Default for Mass {
    fn default() -> Self {
        Self(1.0)
    }
}

#[derive(Component, Copy, Clone, Debug, Default)]
pub struct PhysicsMaterial {
    pub restitution: f32,
    pub friction: f32,
}

impl PhysicsMaterial {
    pub const fn concrete() -> Self {
        Self {
            restitution: 0.1,
            friction: 0.6,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub entity: Entity,
    pub normal: Vec3,
    pub point: Vec3,
    pub penetration: f32,
    pub depenetrate: bool,
}

#[derive(Component, Clone, Debug, Default)]
pub struct Contacts(pub Vec<Contact>);

impl Contacts {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn add(&mut self, entity: Entity, normal: Vec3, point: Vec3, penetration: f32, depenetrate: bool) {
        self.0.push(Contact {
            entity,
            normal,
            point,
            penetration,
            depenetrate,
        });
    }
}
