#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AngleMode {
    #[default]
    Degrees,
    Radians,
}
/// sin of an angle in degrees
pub fn sin_deg(x: f64) -> f64 {
    let r = x.rem_euclid(360.0);

    match r {
        0.0 | 180.0 | 360.0 => 0.0,
        30.0 | 150.0 => 0.5,
        90.0 => 1.0,
        210.0 | 330.0 => -0.5,
        270.0 => -1.0,
        _ => r.to_radians().sin(),
    }
}

/// cos of an angle in degrees
pub fn cos_deg(x: f64) -> f64 {
    sin_deg(x + 90.0)
}

/// tan of an angle in degrees
pub fn tan_deg(x: f64) -> f64 {
    let r = x.rem_euclid(180.0);
    match r {
        0.0 | 180.0 => 0.0,
        45.0 => 1.0,
        90.0 => f64::INFINITY,
        135.0 => -1.0,
        _ => r.to_radians().tan(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_exact_degree_values() {
        assert_eq!(sin_deg(0.0), 0.0);
        assert_eq!(sin_deg(30.0), 0.5);
        assert_eq!(sin_deg(90.0), 1.0);
        assert_eq!(sin_deg(180.0), 0.0);
        assert_eq!(sin_deg(270.0), -1.0);
        assert_eq!(cos_deg(90.0), 0.0);
        assert_eq!(cos_deg(60.0), 0.5);
        assert_eq!(cos_deg(180.0), -1.0);
        assert_eq!(sin_deg(-30.0), -0.5);
        assert_eq!(sin_deg(390.0), 0.5);
        assert_eq!(tan_deg(45.0), 1.0);
        assert!(tan_deg(90.0).is_infinite());
    }
}
