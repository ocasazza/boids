use rand::Rng;
use glam::Vec3;

pub fn get_random_vec3() -> Vec3 {
    let mut rng = rand::rng();
    // create a random vector with positive components for use as container bounds
    Vec3::new(
        rng.random_range(5.0..=50.0),
        rng.random_range(5.0..=50.0),
        rng.random_range(5.0..=50.0),
    )
}

pub fn get_random_vec3_in_container(container: Vec3) -> Vec3 {
    let mut rng = rand::rng();
    // ensure we have valid positive ranges for sampling
    let safe_container = container.abs().max(Vec3::splat(1.0));
    Vec3::new(
        rng.random_range(-safe_container.x..=safe_container.x),
        rng.random_range(-safe_container.y..=safe_container.y),
        rng.random_range(-safe_container.z..=safe_container.z),
    )
}
