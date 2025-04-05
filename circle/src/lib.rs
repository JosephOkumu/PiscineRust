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

fn main() {
    let circle = Circle::new(500.0, 500.0, 150.0);
    let circle1 = Circle {
        center: Point(80.0, 115.0),
        radius: 30.0,
    };
    let point_a = Point(1.0, 1.0);
    let point_b = Point(0.0, 0.0);
    println!("circle = {:?} area = {}", circle, circle.area());
    println!("circle = {:?} diameter = {}", circle, circle.diameter());
    println!("circle1 = {:?} diameter = {}", circle1, circle1.diameter());
    println!(
        "circle and circle1 intersect = {}",
        circle.intersect(circle1)
    );

    println!(
        "distance between {:?} and {:?} is {}",
        point_a,
        point_b,
        point_a.distance(point_b)
    );
}