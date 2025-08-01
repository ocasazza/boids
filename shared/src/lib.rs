mod boid;
mod flock;
mod octotree;
mod species;
mod util;

pub use boid::Boid;
pub use flock::Flock;
pub use species::{Species, SpeciesConstraints};

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_boid_creation() {
        let mut flock = Flock::new(util::get_random_vec3(), 999);
        let species_id = flock.add_species(Species::default());
        let container = util::get_random_vec3();
        let position = util::get_random_vec3_in_container(container);
        let _boid = boid::Boid::new_with_species_id(position, species_id);
    }

    #[test]
    fn test_flock_creation() {
        let flock = Flock::new(util::get_random_vec3(), 10);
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
            .inter_species_multipliers(1.2, 1.2, 1.2)
            .build();

        let container = util::get_random_vec3();
        let mut flock = Flock::new(container, 0);
        let species_id = flock.add_species(species);
        flock.add_boids(5, species_id);
        assert_eq!(flock.len(), 6);
    }
}
