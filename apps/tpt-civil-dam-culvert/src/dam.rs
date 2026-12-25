//! Lumped small dam (concept level): spillway head from the design flood, dam crest and height,
//! and a trapezoidal homogeneous embankment volume along the valley crest length.
//!
//! Simplifications: the embankment is a constant trapezoidal section along the crest length (end
//! effects and foundation cut-off ignored); no seepage, slope stability, settlement or dam
//! break. Concept level only.

use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;

use crate::weir;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Input {
    /// Spillway crest length, m.
    pub spillway_length_m: f64,
    pub contractions: u8,
    /// Design flood peak, m³/s.
    pub design_flood_m3s: f64,
    /// Full supply level (spillway crest), m.
    pub fsl_m: f64,
    /// Lowest foundation level, m.
    pub foundation_m: f64,
    /// Embankment length along the crest, m.
    pub crest_length_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub upstream_slope: f64,
    pub downstream_slope: f64,
    pub crest_width_m: f64,
    pub freeboard_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Design {
    pub design_head_m: f64,
    pub crest_level_m: f64,
    pub height_m: f64,
    pub section_area_m2: f64,
    pub volume_m3: f64,
    pub spillway_length_m: f64,
}

pub fn check_input(i: &Input) -> Result<(), ValidationError> {
    check_range("spillway_length_m", i.spillway_length_m, 1.0, 5.0e3)?;
    check_range("design_flood_m3s", i.design_flood_m3s, 0.0, 1.0e6)?;
    check_range("fsl_m", i.fsl_m, -1000.0, 10_000.0)?;
    check_range("foundation_m", i.foundation_m, -1000.0, 10_000.0)?;
    check_range("crest_length_m", i.crest_length_m, 1.0, 1.0e5)?;
    if i.contractions > 2 {
        return Err(ValidationError::InvalidChoice {
            field: "contractions",
            value: i.contractions.to_string(),
            allowed: "0, 1 or 2".into(),
        });
    }
    Ok(())
}

pub fn design(i: &Input, g: &Geometry, coeff: f64) -> Result<Design, DamError> {
    check_input(i)?;
    let head = weir::head_for_flow_m(
        i.design_flood_m3s,
        i.spillway_length_m,
        i.contractions,
        coeff,
    );
    let crest = i.fsl_m + head + g.freeboard_m;
    let h = crest - i.foundation_m;
    if h <= 0.0 {
        return Err(DamError::CrestBelowFoundation);
    }
    let area = h * g.crest_width_m + h * h * (g.upstream_slope + g.downstream_slope) / 2.0;
    Ok(Design {
        design_head_m: head,
        crest_level_m: crest,
        height_m: h,
        section_area_m2: area,
        volume_m3: area * i.crest_length_m,
        spillway_length_m: i.spillway_length_m,
    })
}

#[derive(Debug, thiserror::Error)]
pub enum DamError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error("the design crest is not above the foundation")]
    CrestBelowFoundation,
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: f64 = 1.84;

    fn geometry() -> Geometry {
        Geometry {
            upstream_slope: 2.5,
            downstream_slope: 2.0,
            crest_width_m: 6.0,
            freeboard_m: 1.0,
        }
    }

    fn input() -> Input {
        Input {
            spillway_length_m: 40.0,
            contractions: 2,
            design_flood_m3s: 120.0,
            fsl_m: 100.0,
            foundation_m: 90.0,
            crest_length_m: 250.0,
        }
    }

    #[test]
    fn section_and_volume_hand_calculated() {
        // Height 10 m (given): area = 10·6 + 100·(2.5 + 2.0)/2 = 60 + 225 = 285 m².
        let mut i = input();
        // Fix the foundation so that the crest sits exactly 10 m above it.
        let head = weir::head_for_flow_m(i.design_flood_m3s, i.spillway_length_m, 2, C);
        i.foundation_m = i.fsl_m + head + 1.0 - 10.0;
        let d = design(&i, &geometry(), C).unwrap();
        assert!((d.height_m - 10.0).abs() < 1e-9);
        assert!((d.section_area_m2 - 285.0).abs() < 1e-9);
        assert!((d.volume_m3 - 285.0 * 250.0).abs() < 1e-6);
    }

    #[test]
    fn design_head_passes_the_design_flood() {
        let d = design(&input(), &geometry(), C).unwrap();
        // The head is consistent with the spillway capacity.
        assert!((weir::capacity_m3s(40.0, d.design_head_m, 2, C) - 120.0).abs() < 1e-6);
        assert!((d.crest_level_m - (100.0 + d.design_head_m + 1.0)).abs() < 1e-12);
        assert!((d.height_m - (d.crest_level_m - 90.0)).abs() < 1e-12);
    }

    #[test]
    fn rejects_crest_below_foundation() {
        let mut i = input();
        i.foundation_m = 200.0;
        assert!(matches!(
            design(&i, &geometry(), C),
            Err(DamError::CrestBelowFoundation)
        ));
    }
}
