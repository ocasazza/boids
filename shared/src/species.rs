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

/// Builder pattern for creating Species with optional parameters
pub struct SpeciesBuilder {
    species: Species,
}

impl Species {

    /// Create a species builder for easier configuration
    pub fn builder() -> SpeciesBuilder {
        SpeciesBuilder::new()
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

impl Default for Species {
    fn default() -> Self {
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
}

impl SpeciesBuilder {
    pub fn new() -> Self {
        Self {
            species: Species::default(),
        }
    }

    pub fn alignment_radius(mut self, radius: f32) -> Self {
        self.species.alignment_radius = radius;
        self
    }

    pub fn cohesion_radius(mut self, radius: f32) -> Self {
        self.species.cohesion_radius = radius;
        self
    }

    pub fn separation_radius(mut self, radius: f32) -> Self {
        self.species.separation_radius = radius;
        self
    }

    pub fn forces(mut self, alignment: f32, cohesion: f32, separation: f32) -> Self {
        self.species.alignment_force = alignment;
        self.species.cohesion_force = cohesion;
        self.species.separation_force = separation;
        self
    }

    pub fn max_speed(mut self, speed: f32) -> Self {
        self.species.max_speed = speed;
        self
    }

    pub fn max_force(mut self, force: f32) -> Self {
        self.species.max_force = force;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.species.size = size;
        self
    }

    pub fn color(mut self, color: u32) -> Self {
        self.species.color = color;
        self
    }

    pub fn spawn_rate_multiplier(mut self, multiplier: f32) -> Self {
        self.species.spawn_rate_multiplier = multiplier;
        self
    }

    pub fn inter_species_multipliers(mut self, alignment: f32, cohesion: f32, separation: f32) -> Self {
        self.species.other_species_alignment_multiplier = alignment;
        self.species.other_species_cohesion_multiplier = cohesion;
        self.species.other_species_separation_multiplier = separation;
        self
    }

    pub fn build(self) -> Species {
        self.species
    }
}

impl Default for SpeciesBuilder {
    fn default() -> Self {
        Self::new()
    }
}
