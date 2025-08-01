use glam::Vec3;
use rand::Rng;
use std::collections::HashMap;

use crate::boid::Boid;
use crate::octotree::{BoundingBox, Octotree};
use crate::species::Species;
use crate::util;

pub struct Flock {
    boids: Vec<Boid>,
    species: HashMap<usize, Species>,
    next_species_id: usize,
    container: Vec3,
}

impl Flock {
    pub fn new(container: Vec3, count: usize) -> Self {
        let mut flock = Self {
            boids: Vec::new(),
            species: HashMap::new(),
            next_species_id: 0,
            container,
        };

        // Create a default species with neutral inter-species behavior
        let default_species = Species::builder()
            .alignment_radius(50.0)
            .cohesion_radius(50.0)
            .separation_radius(25.0)
            .forces(1.0, 1.0, 1.0)
            .max_speed(4.0)
            .max_force(0.1)
            .size(5.0)
            .color(0xFF0000FF)
            .spawn_rate_multiplier(1.0)
            .inter_species_multipliers(0.5, 0.5, 1.5)
            .build();
        let default_species_id = flock.add_species(default_species);
        flock.add_boids(count, default_species_id);
        flock
    }

    pub fn add_species(&mut self, species: Species) -> usize {
        let id = self.next_species_id;
        self.species.insert(id, species);
        self.next_species_id += 1;
        id
    }

    pub fn update_species(&mut self, species_id: usize, species: Species) -> bool {
        if let std::collections::hash_map::Entry::Occupied(mut e) = self.species.entry(species_id) {
            e.insert(species);
            true
        } else {
            false
        }
    }

    pub fn remove_species(&mut self, species_id: usize) -> bool {
        // Remove the species from the species HashMap
        if self.species.remove(&species_id).is_some() {
            // Remove all boids that belong to this species
            self.boids.retain(|boid| boid.species_id != species_id);
            true
        } else {
            false
        }
    }

    pub fn add_boids(&mut self, count: usize, species_id: usize) {
        if !self.species.contains_key(&species_id) {
            return;
        }

        let spawn_multiplier = self.species[&species_id].spawn_rate_multiplier;
        let adjusted_count = (count as f32 * spawn_multiplier).round() as usize;

        let new_boids: Vec<Boid> = (0..adjusted_count)
            .map(|_| {
                Boid::new_with_species_id(
                    util::get_random_vec3_in_container(self.container),
                    species_id,
                )
            })
            .collect();
        self.boids.extend(new_boids);
    }

    pub fn add_boid_at(&mut self, position: Vec3, species_id: usize) {
        if !self.species.contains_key(&species_id) {
            return;
        }
        self.boids.push(Boid::new_with_species_id(
            position,
            species_id,
        ));
    }

    pub fn remove_random_boid(&mut self) {
        if !self.boids.is_empty() {
            let index = rand::rng().random_range(0..self.boids.len());
            self.boids.swap_remove(index);
        }
    }

    pub fn update(&mut self) {
        let boundary = BoundingBox::new(
            self.container / 2.0,
            self.container / 2.0,
        );

        // Pre-calculate octotree capacity based on flock size
        let capacity = (self.boids.len() as f32).sqrt().ceil() as usize;
        let mut octotree = Octotree::new(boundary, capacity);

        // Build octotree
        for (i, boid) in self.boids.iter().enumerate() {
            octotree.insert(boid.position, i);
        }

        // Pre-allocate nearby vector with estimated capacity
        let mut nearby = Vec::with_capacity(32);

        // Calculate forces for all boids first
        let mut forces = Vec::with_capacity(self.boids.len());
        for boid in &self.boids {
            let species = &self.species[&boid.species_id];

            let query_boundary = BoundingBox::new(
                boid.position,
                Vec3::splat(species.alignment_radius),
            );

            nearby.clear();
            octotree.query(&query_boundary, &mut nearby);

            // Calculate forces
            forces.push((
                boid.calculate_forces(&nearby, &self.boids, species),
                species.max_speed,
            ));
        }

        // Update positions with calculated forces
        for (i, boid) in self.boids.iter_mut().enumerate() {
            let (force, max_speed) = forces[i];

            // Apply force and update position
            boid.apply_force(force);
            boid.velocity += boid.acceleration;
            boid.velocity = boid.velocity.clamp_length_max(max_speed);
            boid.position += boid.velocity;
            boid.acceleration = Vec3::ZERO;

            // Wrap around container edges in 3D
            boid.position.x = (boid.position.x + self.container.x) % self.container.x;
            boid.position.y = (boid.position.y + self.container.y) % self.container.y;
            boid.position.z = (boid.position.z + self.container.z) % self.container.z;
        }
    }

    pub fn get_boids(&self) -> Vec<f32> {
        // Pre-allocate with exact capacity (9 values per boid: x, y, z, size, angle, r, g, b, a)
        let capacity = self.boids.len() * 9;
        let mut data = Vec::with_capacity(capacity);
        // Process boids in chunks for better cache utilization
        for chunk in self.boids.chunks(64) {
            for boid in chunk {
                let species = &self.species[&boid.species_id];
                let color = species.color;
                let angle = boid.velocity.y.atan2(boid.velocity.x);
                data.extend_from_slice(&[
                    boid.position.x,
                    boid.position.y,
                    boid.position.z,  // Add Z coordinate for full 3D support
                    species.size,
                    angle,
                    ((color >> 24) & 0xFF) as f32 / 255.0,
                    ((color >> 16) & 0xFF) as f32 / 255.0,
                    ((color >> 8) & 0xFF) as f32 / 255.0,
                    (color & 0xFF) as f32 / 255.0,
                ]);
            }
        }
        data
    }

    // pub fn get_boids_wasm(&self) -> js_sys::Float32Array {
    //     let data = self.get_boids();
    //     js_sys::Float32Array::from(&data[..])
    // }

    pub fn len(&self) -> usize {
        self.boids.len()
    }

    pub fn is_empty(&self) -> bool {
        self.boids.is_empty()
    }

    pub fn set_size(&mut self, target_size: usize) {
        let current_size = self.boids.len();
        if target_size > current_size {
            // Add more boids with default species
            let default_species = Species::builder()
                .alignment_radius(50.0)
                .cohesion_radius(50.0)
                .separation_radius(25.0)
                .forces(1.0, 1.0, 1.0)
                .max_speed(4.0)
                .max_force(0.1)
                .size(5.0)
                .color(0xFF0000FF)
                .spawn_rate_multiplier(1.0)
                .inter_species_multipliers(0.5, 0.5, 1.5)
                .build();
            let species_id = self.add_species(default_species);
            self.add_boids(target_size - current_size, species_id);
        } else if target_size < current_size {
            self.boids.truncate(target_size);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::util;

    use super::*;

    #[test]
    fn test_boid_creation() {
        let container = util::get_random_vec3();
        let mut flock = Flock::new(container, 0);
        let species_id = flock.add_species(Species::default());
        let position = util::get_random_vec3_in_container(container);
        let boid = Boid::new_with_species_id(position, species_id);
        assert_eq!(boid.position.x, position.x);
        assert_eq!(boid.position.y, position.y);
        assert_eq!(boid.position.z, position.z);
    }

    #[test]
    fn test_flock_creation() {
        let container = util::get_random_vec3();
        let flock = Flock::new(container, 10);
        assert_eq!(flock.len(), 10);
    }

    #[test]
    fn test_species_creation() {
        let species = Species::builder()
            .alignment_radius(40.0)
            .cohesion_radius(45.0)
            .separation_radius(20.0)
            .forces(1.2, 0.8, 1.5)
            .max_speed(3.0)
            .max_force(0.2)
            .size(6.0)
            .color(0xFF0000FF)
            .spawn_rate_multiplier(1.2)
            .inter_species_multipliers(0.5, 0.5, 1.5)
            .build();

        assert_eq!(species.alignment_radius, 40.0);
        assert_eq!(species.cohesion_radius, 45.0);
        assert_eq!(species.separation_radius, 20.0);
        assert_eq!(species.alignment_force, 1.2);
        assert_eq!(species.cohesion_force, 0.8);
        assert_eq!(species.separation_force, 1.5);
        assert_eq!(species.max_speed, 3.0);
        assert_eq!(species.max_force, 0.2);
        assert_eq!(species.size, 6.0);
        assert_eq!(species.color, 0xFF0000FF);
        assert_eq!(species.spawn_rate_multiplier, 1.2);
    }

    #[test]
    fn test_multiple_species() {
        let container = util::get_random_vec3();
        let mut flock = Flock::new(container, 10);
        let fast_species = Species::builder()
            .alignment_radius(50.0)
            .cohesion_radius(50.0)
            .separation_radius(25.0)
            .forces(1.0, 1.0, 1.0)
            .max_speed(6.0)
            .max_force(0.2)
            .size(8.0)
            .color(0x00FF00FF)
            .spawn_rate_multiplier(1.5)
            .inter_species_multipliers(0.5, 0.5, 1.5)
            .build();
        let species_id = flock.add_species(fast_species);
        flock.add_boids(5, species_id);

        // With spawn_rate_multiplier of 1.5, 5 requested boids should become 7 or 8
        assert!(flock.len() >= 17 && flock.len() <= 18);
    }

    #[test]
    fn test_species_update() {
        let container = util::get_random_vec3();
        let mut flock = Flock::new(container, 10);
        let species_id = flock.add_species(Species::default());
        let updated_species = Species::builder()
            .alignment_radius(60.0)
            .cohesion_radius(60.0)
            .separation_radius(30.0)
            .forces(1.2, 0.8, 1.5)
            .max_speed(5.0)
            .max_force(0.3)
            .size(7.0)
            .color(0x0000FFFF)
            .spawn_rate_multiplier(1.0)
            .inter_species_multipliers(0.5, 0.5, 1.5)
            .build();
        assert!(flock.update_species(species_id, updated_species));
    }
}
