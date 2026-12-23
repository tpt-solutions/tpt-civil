//! Pavement layers shared by road and airfield apps (spec Phase 7, P6: extracted when a second
//! domain needed them). Thicknesses are in millimetres, from the top down. Volumes are per area.

use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;

/// Accepted thickness range for any one layer, mm.
pub const LAYER_RANGE_MM: (f64, f64) = (50.0, 1000.0);

/// Pavement layer thicknesses, in millimetres, from the top down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layers {
    pub asphalt_mm: f64,
    pub base_mm: f64,
    pub subbase_mm: f64,
}

impl Layers {
    pub fn new(asphalt_mm: f64, base_mm: f64, subbase_mm: f64) -> Result<Self, ValidationError> {
        check_range("asphalt_mm", asphalt_mm, LAYER_RANGE_MM.0, LAYER_RANGE_MM.1)?;
        check_range("base_mm", base_mm, LAYER_RANGE_MM.0, LAYER_RANGE_MM.1)?;
        check_range("subbase_mm", subbase_mm, LAYER_RANGE_MM.0, LAYER_RANGE_MM.1)?;
        Ok(Layers {
            asphalt_mm,
            base_mm,
            subbase_mm,
        })
    }

    /// Total pavement thickness, mm.
    pub fn total_mm(&self) -> f64 {
        self.asphalt_mm + self.base_mm + self.subbase_mm
    }

    /// Volumes (asphalt, base, subbase) in m³ for `area_m2` of pavement.
    pub fn volumes_m3(&self, area_m2: f64) -> (f64, f64, f64) {
        (
            area_m2 * self.asphalt_mm / 1000.0,
            area_m2 * self.base_mm / 1000.0,
            area_m2 * self.subbase_mm / 1000.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_are_area_times_thickness() {
        let l = Layers::new(100.0, 250.0, 300.0).unwrap();
        assert!((l.total_mm() - 650.0).abs() < 1e-12);
        let (a, b, s) = l.volumes_m3(1000.0);
        assert!((a - 100.0).abs() < 1e-9);
        assert!((b - 250.0).abs() < 1e-9);
        assert!((s - 300.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_thickness_outside_range() {
        assert!(Layers::new(10.0, 250.0, 300.0).is_err());
    }
}
