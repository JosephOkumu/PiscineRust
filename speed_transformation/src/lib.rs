// src/lib.rs

pub fn km_per_hour_to_meters_per_second(km_h: f64) -> f64 {
    km_h * (5.0 / 18.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_km_per_hour_to_meters_per_second() {
        let result = km_per_hour_to_meters_per_second(100.0);
        assert!((result - 27.77777777777778).abs() < 0.0000001);
        assert!((km_per_hour_to_meters_per_second(0.0) - 0.0).abs() < 0.0000001);
        assert!((km_per_hour_to_meters_per_second(36.0) - 10.0).abs() < 0.0000001);
    }
}