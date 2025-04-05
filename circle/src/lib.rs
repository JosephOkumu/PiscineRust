#[derive(Debug, Clone, Copy)]
pub struct Circle {
    pub center: Point,
    pub radius: f64
}

impl Circle {
    // Creates a new circle with given x, y coordinates and radius
    pub fn new(x: f64, y: f64, radius: f64) -> Self {
        Circle {
            center: Point(x, y),
            radius
        }
    }
    
    // Returns the diameter of the circle (2 * radius)
    pub fn diameter(&self) -> f64 {
        self.radius * 2.0
    }
    
    // Returns the area of the circle (π * r²)
    pub fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    
    // Checks if this circle intersects with another circle
    pub fn intersect(&self, other: Circle) -> bool {
        // Calculate the distance between centers
        let center_distance = self.center.distance(other.center);
        
        // Circles intersect if the distance between their centers
        // is less than the sum of their radii but greater than
        // the absolute difference of their radii
        let radii_sum = self.radius + other.radius;
        let radii_diff = (self.radius - other.radius).abs();
        
        center_distance < radii_sum && center_distance > radii_diff
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Point(pub f64, pub f64);

impl Point {
    // Calculates the Euclidean distance between two points
    pub fn distance(&self, other: Point) -> f64 {
        let dx = self.0 - other.0;
        let dy = self.1 - other.1;
        
        (dx * dx + dy * dy).sqrt()
    }
}