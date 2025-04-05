#[derive(Debug, Clone, Copy)]
pub struct Point(f64, f64); // x, y coordinates

impl Point {
    // Calculate distance between two points using the distance formula
    pub fn distance(&self, other: Point) -> f64 {
        let dx = self.0 - other.0;
        let dy = self.1 - other.1;
        (dx * dx + dy * dy).sqrt()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub center: Point,
    pub radius: f64,
}

impl Circle {
    // Create a new circle with given x, y coordinates and radius
    pub fn new(x: f64, y: f64, radius: f64) -> Circle {
        Circle {
            center: Point(x, y),
            radius,
        }
    }

    // Calculate diameter (2 * radius)
    pub fn diameter(&self) -> f64 {
        2.0 * self.radius
    }

    // Calculate area (π * r²)
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    // Check if two circles intersect
    // Two circles intersect if the distance between their centers is less than
    // the sum of their radii and greater than the absolute difference of their radii
    pub fn intersect(&self, other: Circle) -> bool {
        let distance = self.center.distance(other.center);
        let sum_radii = self.radius + other.radius;
        let diff_radii = (self.radius - other.radius).abs();
        
        distance < sum_radii && distance > diff_radii
    }
}

// For the usage example to work, we need to make these items visible
// You would typically put this in a module named 'circle'
pub mod circle {
    pub use super::{Circle, Point};
}
