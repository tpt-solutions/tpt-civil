//! Vertical profile: points of intersection (PVIs) joined by grades, with parabolic vertical
//! curves at interior PVIs. Elevations in metres, chainages in metres.
//!
//! Each vertical curve has length `L` centred on its PVI. Its parabola starts at the
//! beginning of vertical curve (BVC) on the incoming tangent and ends at the end (EVC) on the
//! outgoing tangent. Elevation within the curve is
//!     z(x) = E_bvc + g_in (x - bvc) + (g_out - g_in) / (2 L) (x - bvc)^2
//! with E_bvc = E_pvi - g_in L / 2.

use tpt_civil_core::validate::check_range;

use crate::LinearError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pvi {
    pub chainage_m: f64,
    pub elevation_m: f64,
    /// Length of the vertical curve centred on this PVI. Zero for no curve.
    /// Ignored at the first and last PVI.
    pub curve_length_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VerticalProfile {
    pvis: Vec<Pvi>,
    /// Grade of each segment between PVI i and PVI i+1, as a fraction (0.02 = 2 %).
    grades: Vec<f64>,
}

impl VerticalProfile {
    pub fn new(pvis: &[Pvi]) -> Result<Self, LinearError> {
        if pvis.len() < 2 {
            return Err(LinearError::Geometry(
                "vertical profile needs at least two PVIs".into(),
            ));
        }
        for p in pvis {
            check_range("chainage_m", p.chainage_m, -1.0e7, 1.0e7)?;
            check_range("elevation_m", p.elevation_m, -1.0e4, 1.0e4)?;
            check_range("curve_length_m", p.curve_length_m, 0.0, 1.0e5)?;
        }
        for w in pvis.windows(2) {
            if w[1].chainage_m <= w[0].chainage_m {
                return Err(LinearError::Geometry(
                    "PVI chainages must strictly increase".into(),
                ));
            }
        }
        let n = pvis.len();
        let grades: Vec<f64> = pvis
            .windows(2)
            .map(|w| (w[1].elevation_m - w[0].elevation_m) / (w[1].chainage_m - w[0].chainage_m))
            .collect();
        // Each curve extends L/2 either side of its PVI and must not reach the neighbour's curve.
        for i in 1..n - 1 {
            let l = pvis[i].curve_length_m;
            if l == 0.0 {
                continue;
            }
            let back = pvis[i].chainage_m - pvis[i - 1].chainage_m;
            let fwd = pvis[i + 1].chainage_m - pvis[i].chainage_m;
            let back_needed = l / 2.0
                + if i > 1 && pvis[i - 1].curve_length_m > 0.0 {
                    pvis[i - 1].curve_length_m / 2.0
                } else {
                    0.0
                };
            let fwd_needed = l / 2.0
                + if i + 2 < n && pvis[i + 1].curve_length_m > 0.0 {
                    pvis[i + 1].curve_length_m / 2.0
                } else {
                    0.0
                };
            if back_needed > back || fwd_needed > fwd {
                return Err(LinearError::Geometry(format!(
                    "vertical curve at PVI {i} (chainage {}) of length {l} does not fit between its neighbours",
                    pvis[i].chainage_m
                )));
            }
        }
        Ok(VerticalProfile {
            pvis: pvis.to_vec(),
            grades,
        })
    }

    pub fn start_chainage_m(&self) -> f64 {
        self.pvis[0].chainage_m
    }

    pub fn end_chainage_m(&self) -> f64 {
        self.pvis[self.pvis.len() - 1].chainage_m
    }

    /// Grade of segment `i` (between PVI i and i+1), as a fraction.
    pub fn grade(&self, segment: usize) -> Option<f64> {
        self.grades.get(segment).copied()
    }

    /// Design elevation at a chainage within the profile.
    pub fn elevation_at(&self, chainage_m: f64) -> Result<f64, LinearError> {
        let (start, end) = (self.start_chainage_m(), self.end_chainage_m());
        if !(chainage_m >= start - 1e-9 && chainage_m <= end + 1e-9) {
            return Err(LinearError::OutOfRange {
                what: "chainage_m",
                value: chainage_m,
                min: start,
                max: end,
            });
        }
        let x = chainage_m.clamp(start, end);
        // Inside a vertical curve?
        for i in 1..self.pvis.len() - 1 {
            let p = self.pvis[i];
            let l = p.curve_length_m;
            if l == 0.0 {
                continue;
            }
            let bvc = p.chainage_m - l / 2.0;
            let evc = p.chainage_m + l / 2.0;
            if x >= bvc && x <= evc {
                let g_in = self.grades[i - 1];
                let g_out = self.grades[i];
                let e_bvc = p.elevation_m - g_in * l / 2.0;
                let d = x - bvc;
                return Ok(e_bvc + g_in * d + (g_out - g_in) / (2.0 * l) * d * d);
            }
        }
        // On a straight: find the segment containing x.
        let seg = self
            .pvis
            .windows(2)
            .position(|w| x <= w[1].chainage_m)
            .unwrap_or(self.pvis.len() - 2);
        let a = self.pvis[seg];
        Ok(a.elevation_m + self.grades[seg] * (x - a.chainage_m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pvi(ch: f64, el: f64, l: f64) -> Pvi {
        Pvi {
            chainage_m: ch,
            elevation_m: el,
            curve_length_m: l,
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn straight_grades_interpolate_linearly() {
        // 0 to 100 m rising 2 m (2 %), then falling 1 m over 100 m (-1 %).
        let v = VerticalProfile::new(&[
            pvi(0.0, 10.0, 0.0),
            pvi(100.0, 12.0, 0.0),
            pvi(200.0, 11.0, 0.0),
        ])
        .unwrap();
        assert!(close(v.grade(0).unwrap(), 0.02));
        assert!(close(v.elevation_at(50.0).unwrap(), 11.0));
        assert!(close(v.elevation_at(150.0).unwrap(), 11.5));
    }

    #[test]
    fn vertical_curve_passes_through_the_pvi_offset_by_half_the_grade_change() {
        // Symmetric crest: +2 % then -2 % meeting at PVI (100, 12), curve length 40 m.
        // z at the PVI = E_pvi + (g_out - g_in) * L / 8 = 12 + (-0.04) * 40 / 8 = 11.8.
        let v = VerticalProfile::new(&[
            pvi(0.0, 10.0, 0.0),
            pvi(100.0, 12.0, 40.0),
            pvi(200.0, 10.0, 0.0),
        ])
        .unwrap();
        assert!(close(v.elevation_at(100.0).unwrap(), 11.8));
    }

    #[test]
    fn curve_meets_the_tangents_at_its_ends() {
        let v = VerticalProfile::new(&[
            pvi(0.0, 10.0, 0.0),
            pvi(100.0, 12.0, 40.0),
            pvi(200.0, 10.0, 0.0),
        ])
        .unwrap();
        // BVC at 80 lies on the incoming tangent: 12 - 0.02 * 20 = 11.6.
        assert!(close(v.elevation_at(80.0).unwrap(), 11.6));
        // EVC at 120 lies on the outgoing tangent: 12 - 0.02 * 20 = 11.6.
        assert!(close(v.elevation_at(120.0).unwrap(), 11.6));
    }

    #[test]
    fn rejects_curves_that_do_not_fit_and_unordered_pvis() {
        // A 250 m curve at PVI 100 needs 125 m back, but only 100 m exists.
        assert!(VerticalProfile::new(&[
            pvi(0.0, 0.0, 0.0),
            pvi(100.0, 1.0, 250.0),
            pvi(200.0, 0.0, 0.0)
        ])
        .is_err());
        // A 150 m curve fits (75 m each side).
        assert!(VerticalProfile::new(&[
            pvi(0.0, 0.0, 0.0),
            pvi(100.0, 1.0, 150.0),
            pvi(200.0, 0.0, 0.0)
        ])
        .is_ok());
        assert!(VerticalProfile::new(&[pvi(100.0, 0.0, 0.0), pvi(50.0, 0.0, 0.0)]).is_err());
        assert!(VerticalProfile::new(&[pvi(0.0, 0.0, 0.0)]).is_err());
        assert!(VerticalProfile::new(&[pvi(0.0, f64::NAN, 0.0), pvi(10.0, 0.0, 0.0)]).is_err());
    }

    #[test]
    fn elevation_outside_the_profile_is_an_error() {
        let v = VerticalProfile::new(&[pvi(0.0, 0.0, 0.0), pvi(10.0, 1.0, 0.0)]).unwrap();
        assert!(matches!(
            v.elevation_at(11.0),
            Err(LinearError::OutOfRange { .. })
        ));
    }
}
