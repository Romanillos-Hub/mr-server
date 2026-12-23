use super::VideoError;

/// Degrees north, from -90 to 90.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Latitude(f64);

/// Degrees east, from -180 to 180.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Longitude(f64);

impl Latitude {
    pub const MAX: u8 = 90;

    pub fn new(degrees: f64) -> Result<Self, VideoError> {
        if degrees.abs() <= Self::MAX.into() {
            Ok(Self(degrees))
        } else {
            Err(VideoError::LatitudeInvalid)
        }
    }
    pub fn degrees(self) -> f64 {
        self.0
    }
}

impl Longitude {
    pub const MAX: u8 = 180;

    pub fn new(degrees: f64) -> Result<Self, VideoError> {
        if degrees.abs() <= Self::MAX.into() {
            Ok(Self(degrees))
        } else {
            Err(VideoError::LongitudeInvalid)
        }
    }
    pub fn degrees(self) -> f64 {
        self.0
    }
}

/// Where it is on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub latitude: Latitude,
    pub longitude: Longitude,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_somewhere_on_the_map() {
        for fine in [90.0, -90.0, 0.0, 41.259_072_1] {
            assert_eq!(
                Latitude::new(fine).unwrap().degrees().to_bits(),
                fine.to_bits()
            );
        }
        for wrong in [90.1, -90.1, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                Latitude::new(wrong),
                Err(VideoError::LatitudeInvalid)
            ));
        }
        assert!(Longitude::new(-180.0).is_ok());
        for wrong in [-180.1, 180.1, f64::NAN] {
            assert!(matches!(
                Longitude::new(wrong),
                Err(VideoError::LongitudeInvalid)
            ));
        }
    }
}
