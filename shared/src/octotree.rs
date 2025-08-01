#![allow(dead_code)]


use glam::Vec3;
use std::collections::VecDeque;

/// 3D Bounding box for octotree nodes
#[derive(Clone, Debug)]
pub struct BoundingBox {
    pub center: Vec3,
    pub half_size: Vec3,
}

impl BoundingBox {
    pub fn new(center: Vec3, half_size: Vec3) -> Self {
        Self { center, half_size }
    }

    /// Check if a point is contained within this bounding box
    pub fn contains(&self, point: Vec3) -> bool {
        let min = self.center - self.half_size;
        let max = self.center + self.half_size;
        point.x >= min.x && point.x < max.x
            && point.y >= min.y && point.y < max.y
            && point.z >= min.z && point.z < max.z
    }

    /// Check if this bounding box intersects with another
    pub fn intersects(&self, other: &BoundingBox) -> bool {
        let self_min = self.center - self.half_size;
        let self_max = self.center + self.half_size;
        let other_min = other.center - other.half_size;
        let other_max = other.center + other.half_size;

        !(other_max.x <= self_min.x || other_min.x >= self_max.x
            || other_max.y <= self_min.y || other_min.y >= self_max.y
            || other_max.z <= self_min.z || other_min.z >= self_max.z)
    }

    /// Check if a sphere intersects with this bounding box
    pub fn intersects_sphere(&self, center: Vec3, radius: f32) -> bool {
        let min = self.center - self.half_size;
        let max = self.center + self.half_size;

        // Find the closest point on the box to the sphere center
        let closest = Vec3::new(
            center.x.clamp(min.x, max.x),
            center.y.clamp(min.y, max.y),
            center.z.clamp(min.z, max.z),
        );

        // Check if the distance to the closest point is within the radius
        (closest - center).length_squared() <= radius * radius
    }

    /// Get the volume of this bounding box
    pub fn volume(&self) -> f32 {
        let size = self.half_size * 2.0;
        size.x * size.y * size.z
    }
}

/// Octant indices for the 8 children of an octotree node
#[repr(usize)]
#[derive(Clone, Copy, Debug)]
pub enum Octant {
    BackBottomLeft = 0,
    BackBottomRight = 1,
    BackTopLeft = 2,
    BackTopRight = 3,
    FrontBottomLeft = 4,
    FrontBottomRight = 5,
    FrontTopLeft = 6,
    FrontTopRight = 7,
}

impl Octant {
    /// Get all octants as an array
    pub const fn all() -> [Octant; 8] {
        use Octant::*;
        [
            BackBottomLeft, BackBottomRight, BackTopLeft, BackTopRight,
            FrontBottomLeft, FrontBottomRight, FrontTopLeft, FrontTopRight,
        ]
    }

    /// Calculate which octant a point belongs to relative to a center
    pub fn from_point(point: Vec3, center: Vec3) -> Self {
        let mut index = 0;
        if point.z >= center.z { index |= 4; } // Front
        if point.y >= center.y { index |= 2; } // Top
        if point.x >= center.x { index |= 1; } // Right

        match index {
            0 => Octant::BackBottomLeft,
            1 => Octant::BackBottomRight,
            2 => Octant::BackTopLeft,
            3 => Octant::BackTopRight,
            4 => Octant::FrontBottomLeft,
            5 => Octant::FrontBottomRight,
            6 => Octant::FrontTopLeft,
            7 => Octant::FrontTopRight,
            _ => unreachable!(),
        }
    }

    /// Get the offset for this octant relative to parent center
    pub fn offset(self) -> Vec3 {
        match self {
            Octant::BackBottomLeft => Vec3::new(-1.0, -1.0, -1.0),
            Octant::BackBottomRight => Vec3::new(1.0, -1.0, -1.0),
            Octant::BackTopLeft => Vec3::new(-1.0, 1.0, -1.0),
            Octant::BackTopRight => Vec3::new(1.0, 1.0, -1.0),
            Octant::FrontBottomLeft => Vec3::new(-1.0, -1.0, 1.0),
            Octant::FrontBottomRight => Vec3::new(1.0, -1.0, 1.0),
            Octant::FrontTopLeft => Vec3::new(-1.0, 1.0, 1.0),
            Octant::FrontTopRight => Vec3::new(1.0, 1.0, 1.0),
        }
    }
}

/// Node pool for efficient memory management
pub struct NodePool {
    pool: VecDeque<Box<OctotreeNode>>,
    max_pool_size: usize,
}

impl NodePool {
    pub fn new(max_pool_size: usize) -> Self {
        Self {
            pool: VecDeque::with_capacity(max_pool_size),
            max_pool_size,
        }
    }

    pub fn acquire(&mut self, boundary: BoundingBox, capacity: usize) -> Box<OctotreeNode> {
        if let Some(mut node) = self.pool.pop_front() {
            node.reset(boundary, capacity);
            node
        } else {
            Box::new(OctotreeNode::new(boundary, capacity))
        }
    }

    pub fn release(&mut self, node: Box<OctotreeNode>) {
        if self.pool.len() < self.max_pool_size {
            self.pool.push_back(node);
        }
    }
}

/// A single node in the octotree
pub struct OctotreeNode {
    pub boundary: BoundingBox,
    pub capacity: usize,
    pub points: Vec<(Vec3, usize)>,
    pub divided: bool,
    pub children: [Option<Box<OctotreeNode>>; 8],
    pub depth: u32,
}

impl OctotreeNode {
    pub fn new(boundary: BoundingBox, capacity: usize) -> Self {
        Self {
            boundary,
            capacity,
            points: Vec::with_capacity(capacity),
            divided: false,
            children: [None, None, None, None, None, None, None, None],
            depth: 0,
        }
    }

    pub fn reset(&mut self, boundary: BoundingBox, capacity: usize) {
        self.boundary = boundary;
        self.capacity = capacity;
        self.points.clear();
        self.divided = false;
        self.children = [None, None, None, None, None, None, None, None];
        self.depth = 0;
    }

    /// Subdivide this node into 8 octants
    pub fn subdivide(&mut self, node_pool: &mut NodePool, max_depth: u32) {
        if self.divided || self.depth >= max_depth {
            return;
        }

        let quarter_size = self.boundary.half_size / 2.0;

        for octant in Octant::all() {
            let offset = octant.offset() * quarter_size;
            let child_center = self.boundary.center + offset;
            let child_boundary = BoundingBox::new(child_center, quarter_size);

            let mut child = node_pool.acquire(child_boundary, self.capacity);
            child.depth = self.depth + 1;
            self.children[octant as usize] = Some(child);
        }

        self.divided = true;
    }

    /// Insert a point into this node
    pub fn insert(&mut self, point: Vec3, index: usize, node_pool: &mut NodePool, max_depth: u32) -> bool {
        if !self.boundary.contains(point) {
            return false;
        }

        // If we have space and haven't subdivided, store the point here
        if self.points.len() < self.capacity && !self.divided {
            self.points.push((point, index));
            return true;
        }

        // If we need to subdivide
        if !self.divided {
            self.subdivide(node_pool, max_depth);

            // Redistribute existing points to children
            let existing_points = std::mem::take(&mut self.points);
            for (existing_point, existing_index) in existing_points {
                let octant = Octant::from_point(existing_point, self.boundary.center);
                if let Some(ref mut child) = self.children[octant as usize] {
                    child.insert(existing_point, existing_index, node_pool, max_depth);
                }
            }
        }

        // Insert the new point into the appropriate child
        if self.divided {
            let octant = Octant::from_point(point, self.boundary.center);
            if let Some(ref mut child) = self.children[octant as usize] {
                return child.insert(point, index, node_pool, max_depth);
            }
        }

        false
    }

    /// Query points within a bounding box
    pub fn query_box(&self, range: &BoundingBox, found: &mut Vec<(Vec3, usize)>) {
        if !self.boundary.intersects(range) {
            return;
        }

        // Check points in this node
        for &(point, index) in &self.points {
            if range.contains(point) {
                found.push((point, index));
            }
        }

        // Recursively check children
        if self.divided {
            for child_opt in &self.children {
                if let Some(ref child) = child_opt {
                    child.query_box(range, found);
                }
            }
        }
    }

    /// Query points within a sphere
    pub fn query_sphere(&self, center: Vec3, radius: f32, found: &mut Vec<(Vec3, usize)>) {
        if !self.boundary.intersects_sphere(center, radius) {
            return;
        }

        let radius_sq = radius * radius;

        // Check points in this node
        for &(point, index) in &self.points {
            if (point - center).length_squared() <= radius_sq {
                found.push((point, index));
            }
        }

        // Recursively check children
        if self.divided {
            for child_opt in &self.children {
                if let Some(ref child) = child_opt {
                    child.query_sphere(center, radius, found);
                }
            }
        }
    }

    /// Query points within a sphere with early termination
    pub fn query_sphere_limited(&self, center: Vec3, radius: f32, found: &mut Vec<(Vec3, usize)>, max_results: usize) -> bool {
        if !self.boundary.intersects_sphere(center, radius) || found.len() >= max_results {
            return found.len() >= max_results;
        }

        let radius_sq = radius * radius;

        // Check points in this node
        for &(point, index) in &self.points {
            if found.len() >= max_results {
                return true;
            }
            if (point - center).length_squared() <= radius_sq {
                found.push((point, index));
            }
        }

        // Recursively check children
        if self.divided && found.len() < max_results {
            for child_opt in &self.children {
                if let Some(ref child) = child_opt {
                    if child.query_sphere_limited(center, radius, found, max_results) {
                        return true;
                    }
                }
            }
        }

        found.len() >= max_results
    }

    /// Get the number of points stored in this subtree
    pub fn count_points(&self) -> usize {
        let mut count = self.points.len();
        if self.divided {
            for child_opt in &self.children {
                if let Some(ref child) = child_opt {
                    count += child.count_points();
                }
            }
        }
        count
    }
}

/// High-performance 3D Octotree with advanced optimizations
pub struct Octotree {
    root: Option<Box<OctotreeNode>>,
    node_pool: NodePool,
    max_depth: u32,
    boundary: BoundingBox,
    capacity: usize,
}

impl Octotree {
    /// Create a new octotree with the given boundary and capacity
    pub fn new(boundary: BoundingBox, capacity: usize) -> Self {
        Self {
            root: None,
            node_pool: NodePool::new(1000), // Pool up to 1000 nodes
            max_depth: 16, // Limit depth to prevent excessive subdivision
            boundary,
            capacity,
        }
    }

    /// Create a new octotree with custom parameters
    pub fn with_config(boundary: BoundingBox, capacity: usize, max_depth: u32, max_pool_size: usize) -> Self {
        Self {
            root: None,
            node_pool: NodePool::new(max_pool_size),
            max_depth,
            boundary,
            capacity,
        }
    }

    /// Clear the octotree and reset for reuse
    pub fn clear(&mut self) {
        if let Some(root) = self.root.take() {
            self.release_node_recursive(root);
        }
    }

    /// Recursively release nodes back to the pool
    fn release_node_recursive(&mut self, node: Box<OctotreeNode>) {
        let mut node = node;
        if node.divided {
            for child_opt in &mut node.children {
                if let Some(child) = child_opt.take() {
                    self.release_node_recursive(child);
                }
            }
        }
        self.node_pool.release(node);
    }

    /// Insert a point into the octotree
    pub fn insert(&mut self, point: Vec3, index: usize) -> bool {
        if !self.boundary.contains(point) {
            return false;
        }

        if self.root.is_none() {
            self.root = Some(self.node_pool.acquire(self.boundary.clone(), self.capacity));
        }

        if let Some(ref mut root) = self.root {
            root.insert(point, index, &mut self.node_pool, self.max_depth)
        } else {
            false
        }
    }

    /// Query points within a bounding box
    pub fn query_box(&self, range: &BoundingBox, found: &mut Vec<(Vec3, usize)>) {
        if let Some(ref root) = self.root {
            root.query_box(range, found);
        }
    }

    /// Query points within a sphere
    pub fn query_sphere(&self, center: Vec3, radius: f32, found: &mut Vec<(Vec3, usize)>) {
        if let Some(ref root) = self.root {
            root.query_sphere(center, radius, found);
        }
    }

    /// Query points within a sphere with a maximum number of results
    pub fn query_sphere_limited(&self, center: Vec3, radius: f32, found: &mut Vec<(Vec3, usize)>, max_results: usize) {
        if let Some(ref root) = self.root {
            root.query_sphere_limited(center, radius, found, max_results);
        }
    }

    /// Get the total number of points in the octotree
    pub fn count_points(&self) -> usize {
        if let Some(ref root) = self.root {
            root.count_points()
        } else {
            0
        }
    }

    /// Get statistics about the octotree structure
    pub fn stats(&self) -> OctotreeStats {
        if let Some(ref root) = self.root {
            let mut stats = OctotreeStats::default();
            self.collect_stats(root, &mut stats);
            stats
        } else {
            OctotreeStats::default()
        }
    }

    fn collect_stats(&self, node: &OctotreeNode, stats: &mut OctotreeStats) {
        stats.total_nodes += 1;
        stats.total_points += node.points.len();
        stats.max_depth = stats.max_depth.max(node.depth);

        if node.divided {
            stats.internal_nodes += 1;
            for child_opt in &node.children {
                if let Some(ref child) = child_opt {
                    self.collect_stats(child, stats);
                }
            }
        } else {
            stats.leaf_nodes += 1;
            if node.points.len() == node.capacity {
                stats.full_nodes += 1;
            }
        }
    }
}

/// Statistics about the octotree structure
#[derive(Default, Debug)]
pub struct OctotreeStats {
    pub total_nodes: usize,
    pub leaf_nodes: usize,
    pub internal_nodes: usize,
    pub full_nodes: usize,
    pub total_points: usize,
    pub max_depth: u32,
}

// Legacy compatibility - provide the old interface for existing code
pub type Boundary = BoundingBox;
pub type QuadTree = Octotree;

impl BoundingBox {
    /// Create a boundary from legacy 2D parameters (for backward compatibility)
    pub fn from_2d(x: f32, y: f32, width: f32, height: f32, z: f32, depth: f32) -> Self {
        Self {
            center: Vec3::new(x, y, z),
            half_size: Vec3::new(width / 2.0, height / 2.0, depth / 2.0),
        }
    }

    /// Legacy property accessors for backward compatibility
    pub fn x(&self) -> f32 { self.center.x }
    pub fn y(&self) -> f32 { self.center.y }
    pub fn z(&self) -> f32 { self.center.z }
    pub fn width(&self) -> f32 { self.half_size.x * 2.0 }
    pub fn height(&self) -> f32 { self.half_size.y * 2.0 }
    pub fn depth(&self) -> f32 { self.half_size.z * 2.0 }
}

impl Octotree {
    /// Legacy constructor for backward compatibility
    pub fn new_legacy(boundary: BoundingBox, capacity: usize) -> Self {
        Self::new(boundary, capacity)
    }

    /// Legacy query method for backward compatibility
    pub fn query(&self, range: &BoundingBox, found: &mut Vec<(Vec3, usize)>) {
        self.query_box(range, found);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounding_box_contains() {
        let bbox = BoundingBox::new(Vec3::ZERO, Vec3::splat(5.0));
        assert!(bbox.contains(Vec3::new(2.0, 3.0, -4.0)));
        assert!(!bbox.contains(Vec3::new(6.0, 0.0, 0.0)));
    }

    #[test]
    fn test_bounding_box_intersects() {
        let bbox1 = BoundingBox::new(Vec3::ZERO, Vec3::splat(5.0));
        let bbox2 = BoundingBox::new(Vec3::new(3.0, 0.0, 0.0), Vec3::splat(3.0));
        let bbox3 = BoundingBox::new(Vec3::new(10.0, 0.0, 0.0), Vec3::splat(2.0));

        assert!(bbox1.intersects(&bbox2));
        assert!(!bbox1.intersects(&bbox3));
    }

    #[test]
    fn test_octant_from_point() {
        let center = Vec3::ZERO;
        assert_eq!(Octant::from_point(Vec3::new(-1.0, -1.0, -1.0), center) as usize, 0);
        assert_eq!(Octant::from_point(Vec3::new(1.0, 1.0, 1.0), center) as usize, 7);
    }

    #[test]
    fn test_octotree_insert_and_query() {
        let boundary = BoundingBox::new(Vec3::ZERO, Vec3::splat(10.0));
        let mut octotree = Octotree::new(boundary, 4);

        // Insert some points
        assert!(octotree.insert(Vec3::new(1.0, 2.0, 3.0), 0));
        assert!(octotree.insert(Vec3::new(-2.0, -1.0, 1.0), 1));
        assert!(octotree.insert(Vec3::new(5.0, -3.0, -2.0), 2));

        // Query within a region
        let query_box = BoundingBox::new(Vec3::ZERO, Vec3::splat(3.0));
        let mut found = Vec::new();
        octotree.query_box(&query_box, &mut found);

        assert_eq!(found.len(), 2); // Should find points at (1,2,3) and (-2,-1,1)
    }

    #[test]
    fn test_sphere_query() {
        let boundary = BoundingBox::new(Vec3::ZERO, Vec3::splat(10.0));
        let mut octotree = Octotree::new(boundary, 4);

        octotree.insert(Vec3::new(1.0, 0.0, 0.0), 0);
        octotree.insert(Vec3::new(3.0, 0.0, 0.0), 1);
        octotree.insert(Vec3::new(5.0, 0.0, 0.0), 2);

        let mut found = Vec::new();
        octotree.query_sphere(Vec3::ZERO, 2.0, &mut found);

        assert_eq!(found.len(), 1); // Only the point at (1,0,0) should be within radius 2
    }

    #[test]
    fn test_octotree_stats() {
        let boundary = BoundingBox::new(Vec3::ZERO, Vec3::splat(10.0));
        let mut octotree = Octotree::new(boundary, 2);

        // Insert enough points to force subdivision
        for i in 0..10 {
            octotree.insert(Vec3::new(i as f32, 0.0, 0.0), i);
        }

        let stats = octotree.stats();
        assert!(stats.total_nodes > 1);
        assert_eq!(stats.total_points, 10);
    }
}
