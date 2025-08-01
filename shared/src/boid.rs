use crate::{species::Species, util::get_random_vec3};
use glam::Vec3;

#[derive(Clone, Debug)]
pub struct Boid {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub species_id: usize,
}


impl Boid {
    pub fn new_with_species_id(position: Vec3, species_id: usize) -> Self {
        let acceleration = get_random_vec3();
        let velocity = get_random_vec3();
        Self {
            position,
            velocity,
            acceleration,
            species_id,
        }
    }

    pub fn get_x(&self) -> f32 {
        self.position.x
    }
    pub fn get_y(&self) -> f32 {
        self.position.y
    }
    pub fn get_z(&self) -> f32 {
        self.position.y
    }
    pub fn apply_force(&mut self, force: Vec3) {
        self.acceleration += force;
    }
    // Combined force calculation for better performance
    pub fn calculate_forces(&self, nearby_boids: &[(Vec3, usize)], all_boids: &[Boid], species: &Species) -> Vec3 {
        if nearby_boids.is_empty() {
            return Vec3::ZERO;
        }
        // Split nearby boids into same species and other species
        let (same_species, other_species): (Vec<_>, Vec<_>) = nearby_boids.iter()
            .partition(|(_, index)| all_boids[*index].species_id == self.species_id);
        let mut total_force = Vec3::ZERO;

        // Process same species interactions
        if !same_species.is_empty() {
            let count = same_species.len() as f32;
            // Alignment - same species
            let avg_velocity: Vec3 = same_species.iter()
                .map(|&(_, index)| all_boids[index].velocity)
                .sum::<Vec3>() / count;
            let alignment = (avg_velocity.normalize_or_zero() * species.max_speed - self.velocity)
                .clamp_length_max(species.max_force) * species.alignment_force;

            // Cohesion - same species
            let center_of_mass: Vec3 = same_species.iter()
                .map(|&(pos, _)| pos)
                .sum::<Vec3>() / count;
            let cohesion = ((center_of_mass - self.position).normalize_or_zero() * species.max_speed - self.velocity)
                .clamp_length_max(species.max_force) * species.cohesion_force;
            // Separation - same species with stronger minimum distance enforcement
            let mut separation = Vec3::ZERO;
            let min_distance = species.size * 3.0; // Increased minimum distance
            let min_distance_sq = min_distance * min_distance;
            for &(pos, _) in &same_species {
                let offset = self.position - pos;
                let dist_sq = offset.length_squared();
                if dist_sq > 0.0 {
                    let force = if dist_sq < min_distance_sq {
                        // Much stronger repulsion when closer than minimum distance
                        // Use cubic inverse distance (1/r³) for very strong close-range repulsion
                        // Plus additional multiplier of 5.0 for extra strength
                        offset.normalize_or_zero() * (min_distance_sq * min_distance_sq / (dist_sq * dist_sq.sqrt())) * 5.0
                    } else {
                        // Normal inverse square law for further distances
                        offset / dist_sq
                    };
                    separation += force;
                }
            }

            if !separation.is_nan() {
                separation = (separation.normalize_or_zero() * species.max_speed - self.velocity)
                    .clamp_length_max(species.max_force) * species.separation_force;
            }

            total_force += alignment + cohesion + separation;
        }

        // Process other species interactions
        if !other_species.is_empty() {
            let count = other_species.len() as f32;
            // Alignment - other species
            let avg_velocity: Vec3 = other_species.iter()
                .map(|&(_, index)| all_boids[index].velocity)
                .sum::<Vec3>() / count;
            let alignment = (avg_velocity.normalize_or_zero() * species.max_speed - self.velocity)
                .clamp_length_max(species.max_force) * species.alignment_force * species.other_species_alignment_multiplier;
            // Cohesion - other species
            let center_of_mass: Vec3 = other_species.iter()
                .map(|&(pos, _)| pos)
                .sum::<Vec3>() / count;
            let cohesion = ((center_of_mass - self.position).normalize_or_zero() * species.max_speed - self.velocity)
                .clamp_length_max(species.max_force) * species.cohesion_force * species.other_species_cohesion_multiplier;
            // Separation - other species with stronger minimum distance enforcement
            let mut separation = Vec3::ZERO;
            let min_distance = species.size * 3.0; // Increased minimum distance
            let min_distance_sq = min_distance * min_distance;
            for &(pos, _) in &other_species {
                let offset = self.position - pos;
                let dist_sq = offset.length_squared();
                if dist_sq > 0.0 {
                    let force = if dist_sq < min_distance_sq {
                        // Much stronger repulsion when closer than minimum distance
                        // Use cubic inverse distance (1/r³) for very strong close-range repulsion
                        // Plus additional multiplier of 5.0 for extra strength
                        offset.normalize_or_zero() * (min_distance_sq * min_distance_sq / (dist_sq * dist_sq.sqrt())) * 50.0
                    } else {
                        // Normal inverse square law for further distances
                        offset / dist_sq
                    };
                    separation += force;
                }
            }

            if !separation.is_nan() {
                separation = (separation.normalize_or_zero() * species.max_speed - self.velocity)
                    .clamp_length_max(species.max_force) * species.separation_force * species.other_species_separation_multiplier;
            }
            total_force += alignment + cohesion + separation;
        }
        total_force
    }
}
