use rand::Rng;
use glam::Vec3;

pub fn get_random_vec3() -> Vec3 {
    let mut rng = rand::rng();
    // create a random vector in the unit sphere
    Vec3::new(
        rng.random_range(-5.0..=5.0),
        rng.random_range(-5.0..=5.0),
        rng.random_range(-5.0..=5.0),
    ).normalize()
}

pub fn get_random_vec3_in_container(container: Vec3) -> Vec3 {
    let mut rng = rand::rng();
    // create a random vector in the unit sphere
    Vec3::new(
        rng.random_range(-container.x..=container.x),
        rng.random_range(-container.y..=container.y),
        rng.random_range(-container.z..=container.z),
    ).normalize()
}
