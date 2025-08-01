use rand::Rng;

#[derive(Clone, Debug)]
pub struct Species {
    // Behavior radii
    pub alignment_radius: f32,
    pub cohesion_radius: f32,
    pub separation_radius: f32,

    // Force multipliers
    pub alignment_force: f32,
    pub cohesion_force: f32,
    pub separation_force: f32,

    // Movement constraints
    pub max_speed: f32,
    pub max_force: f32,

    // Visual properties
    pub size: f32,
    pub color: u32, // RGBA color as a single u32

    // Spawn properties
    pub spawn_rate_multiplier: f32,

    // Inter-species interaction multipliers
    pub other_species_alignment_multiplier: f32,
    pub other_species_cohesion_multiplier: f32,
    pub other_species_separation_multiplier: f32,
}

impl Species {
    pub fn new(
        alignment_radius: f32,
        cohesion_radius: f32,
        separation_radius: f32,
        alignment_force: f32,
        cohesion_force: f32,
        separation_force: f32,
        max_speed: f32,
        max_force: f32,
        size: f32,
        color: u32,
        spawn_rate_multiplier: f32,
        other_species_alignment_multiplier: f32,
        other_species_cohesion_multiplier: f32,
        other_species_separation_multiplier: f32,
    ) -> Self {
        Self {
            alignment_radius,
            cohesion_radius,
            separation_radius,
            alignment_force,
            cohesion_force,
            separation_force,
            max_speed,
            max_force,
            size,
            color,
            spawn_rate_multiplier,
            other_species_alignment_multiplier,
            other_species_cohesion_multiplier,
            other_species_separation_multiplier,
        }
    }

    pub fn default() -> Self {
        Self {
            alignment_radius: 50.0,
            cohesion_radius: 50.0,
            separation_radius: 25.0,
            alignment_force: 1.0,
            cohesion_force: 1.0,
            separation_force: 1.0,
            max_speed: 4.0,
            max_force: 0.1,
            size: 5.0,
            color: 0xFF0000FF, // Red color
            spawn_rate_multiplier: 1.0,
            other_species_alignment_multiplier: 0.5,
            other_species_cohesion_multiplier: 0.5,
            other_species_separation_multiplier: 1.5,
        }
    }

    pub fn random() -> Self {
        let mut rng = rand::rng();

        // Generate random color components
        let r = rng.random_range(0..=255);
        let g = rng.random_range(0..=255);
        let b = rng.random_range(0..=255);
        let color = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF;

        Self {
            // Radii between 25 and 100
            alignment_radius: rng.random_range(25.0..100.0),
            cohesion_radius: rng.random_range(25.0..100.0),
            separation_radius: rng.random_range(15.0..50.0),

            // Forces between 0.5 and 2.0
            alignment_force: rng.random_range(0.5..2.0),
            cohesion_force: rng.random_range(0.5..2.0),
            separation_force: rng.random_range(0.5..2.0),

            // Speed between 2.0 and 6.0
            max_speed: rng.random_range(2.0..6.0),
            // Force between 0.05 and 0.2
            max_force: rng.random_range(0.05..0.2),

            // Size between 3.0 and 8.0
            size: rng.random_range(3.0..8.0),
            // Random RGB color with full opacity
            color,

            // Spawn rate between 0.5 and 2.0
            spawn_rate_multiplier: rng.random_range(0.5..2.0),

            // Random inter-species interaction multipliers
            other_species_alignment_multiplier: rng.random_range(0.2..1.0),
            other_species_cohesion_multiplier: rng.random_range(0.2..1.0),
            other_species_separation_multiplier: rng.random_range(1.0..2.0),
        }
    }
}
