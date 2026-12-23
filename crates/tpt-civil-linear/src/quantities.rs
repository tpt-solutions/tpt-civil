//! Earthworks quantities per chainage interval, by the average end area method.
//!
//! Stations run from the profile start to its end at `interval_m`, plus the end station.
//! At each station the depth is ground minus design at the centreline, and the template in
//! force at the station gives the cut and fill areas. Each interval's volume is the mean of
//! its two end areas times its length. The template used for an interval is the one in force
//! at its start station. Where cut and fill change sign inside an interval the average-end-area
//! result is approximate; a finer interval reduces the error.

use crate::section::TemplateSchedule;
use crate::vertical::VerticalProfile;
use crate::LinearError;
use tpt_civil_core::validate::check_range;

/// Existing ground as (chainage, elevation) points, strictly increasing in chainage.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundProfile {
    points: Vec<(f64, f64)>,
}

impl GroundProfile {
    pub fn new(points: &[(f64, f64)]) -> Result<Self, LinearError> {
        if points.len() < 2 {
            return Err(LinearError::Geometry(
                "ground profile needs at least two points".into(),
            ));
        }
        for &(ch, el) in points {
            check_range("ground_chainage_m", ch, -1.0e7, 1.0e7)?;
            check_range("ground_elevation_m", el, -1.0e4, 1.0e4)?;
        }
        for w in points.windows(2) {
            if w[1].0 <= w[0].0 {
                return Err(LinearError::Geometry(
                    "ground chainages must strictly increase".into(),
                ));
            }
        }
        Ok(GroundProfile {
            points: points.to_vec(),
        })
    }

    pub fn start_chainage_m(&self) -> f64 {
        self.points[0].0
    }

    pub fn end_chainage_m(&self) -> f64 {
        self.points[self.points.len() - 1].0
    }

    /// Linear interpolation of the ground elevation.
    pub fn elevation_at(&self, chainage_m: f64) -> Result<f64, LinearError> {
        let (start, end) = (self.start_chainage_m(), self.end_chainage_m());
        if !(chainage_m >= start && chainage_m <= end) {
            return Err(LinearError::OutOfRange {
                what: "ground chainage_m",
                value: chainage_m,
                min: start,
                max: end,
            });
        }
        let i = self
            .points
            .windows(2)
            .position(|w| chainage_m <= w[1].0)
            .unwrap_or(self.points.len() - 2);
        let (c0, e0) = self.points[i];
        let (c1, e1) = self.points[i + 1];
        Ok(e0 + (e1 - e0) * (chainage_m - c0) / (c1 - c0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntervalQuantity {
    pub start_m: f64,
    pub end_m: f64,
    pub cut_m3: f64,
    pub fill_m3: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Quantities {
    pub intervals: Vec<IntervalQuantity>,
    pub total_cut_m3: f64,
    pub total_fill_m3: f64,
}

/// Earthworks quantities for a design profile over existing ground.
pub fn earthworks(
    profile: &VerticalProfile,
    ground: &GroundProfile,
    templates: &TemplateSchedule,
    interval_m: f64,
) -> Result<Quantities, LinearError> {
    check_range("interval_m", interval_m, 1.0, 500.0)?;
    let start = profile.start_chainage_m();
    let end = profile.end_chainage_m();

    let mut stations = Vec::new();
    let mut s = start;
    while s < end - 1e-9 {
        stations.push(s);
        s += interval_m;
    }
    stations.push(end);

    // Depth (ground minus design) at each station.
    let mut depths = Vec::with_capacity(stations.len());
    for &st in &stations {
        depths.push(ground.elevation_at(st)? - profile.elevation_at(st)?);
    }

    let mut intervals = Vec::with_capacity(stations.len().saturating_sub(1));
    let (mut total_cut, mut total_fill) = (0.0, 0.0);
    for i in 0..stations.len() - 1 {
        let len = stations[i + 1] - stations[i];
        // Both end areas use the template in force at the interval start.
        let t = templates.template_at(stations[i]);
        let cut = 0.5 * (t.cut_area_m2(depths[i]) + t.cut_area_m2(depths[i + 1])) * len;
        let fill = 0.5 * (t.fill_area_m2(depths[i]) + t.fill_area_m2(depths[i + 1])) * len;
        total_cut += cut;
        total_fill += fill;
        intervals.push(IntervalQuantity {
            start_m: stations[i],
            end_m: stations[i + 1],
            cut_m3: cut,
            fill_m3: fill,
        });
    }
    Ok(Quantities {
        intervals,
        total_cut_m3: total_cut,
        total_fill_m3: total_fill,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::section::SectionTemplate;
    use crate::vertical::Pvi;

    fn flat_profile(elev: f64, length: f64) -> VerticalProfile {
        VerticalProfile::new(&[
            Pvi {
                chainage_m: 0.0,
                elevation_m: elev,
                curve_length_m: 0.0,
            },
            Pvi {
                chainage_m: length,
                elevation_m: elev,
                curve_length_m: 0.0,
            },
        ])
        .unwrap()
    }

    fn flat_ground(elev: f64, length: f64) -> GroundProfile {
        GroundProfile::new(&[(0.0, elev), (length, elev)]).unwrap()
    }

    fn template() -> SectionTemplate {
        // Formation: 2 lanes of 3.5 m, shoulders 1 m each side -> W = 9 m. Batters 2H:1V.
        SectionTemplate::new(2, 3.5, 1.0, 2.0, 2.0).unwrap()
    }

    #[test]
    fn section_areas_hand_calculated() {
        let t = template();
        assert!((t.formation_width_m() - 9.0).abs() < 1e-12);
        // Cut 1 m: 9*1 + 2*1 = 11 m2.
        assert!((t.cut_area_m2(1.0) - 11.0).abs() < 1e-12);
        // Fill 2 m: 9*2 + 2*4 = 26 m2.
        assert!((t.fill_area_m2(-2.0) - 26.0).abs() < 1e-12);
        assert_eq!(t.cut_area_m2(-1.0), 0.0);
        assert_eq!(t.fill_area_m2(1.0), 0.0);
    }

    #[test]
    fn constant_cut_gives_area_times_length() {
        // Ground 1 m above a flat design over 100 m: cut area 11 m2 everywhere, so 1100 m3.
        let q = earthworks(
            &flat_profile(10.0, 100.0),
            &flat_ground(11.0, 100.0),
            &TemplateSchedule::new(&[(0.0, template())]).unwrap(),
            20.0,
        )
        .unwrap();
        assert!((q.total_cut_m3 - 1100.0).abs() < 1e-9);
        assert_eq!(q.total_fill_m3, 0.0);
        assert_eq!(q.intervals.len(), 5);
    }

    #[test]
    fn constant_fill_gives_area_times_length() {
        // Ground 2 m below design: fill 26 m2 over 50 m = 1300 m3.
        let q = earthworks(
            &flat_profile(10.0, 50.0),
            &flat_ground(8.0, 50.0),
            &TemplateSchedule::new(&[(0.0, template())]).unwrap(),
            10.0,
        )
        .unwrap();
        assert!((q.total_fill_m3 - 1300.0).abs() < 1e-9);
        assert_eq!(q.total_cut_m3, 0.0);
    }

    #[test]
    fn template_change_applies_from_its_chainage() {
        let narrow = SectionTemplate::new(1, 3.5, 0.5, 2.0, 2.0).unwrap(); // W = 4.5
        let sched = TemplateSchedule::new(&[(0.0, template()), (50.0, narrow)]).unwrap();
        // Cut 1 m everywhere; first half uses W = 9 (area 11), second half W = 4.5 (area 6.5).
        let q = earthworks(
            &flat_profile(10.0, 100.0),
            &flat_ground(11.0, 100.0),
            &sched,
            50.0,
        )
        .unwrap();
        assert!((q.intervals[0].cut_m3 - 11.0 * 50.0).abs() < 1e-9);
        assert!((q.intervals[1].cut_m3 - 6.5 * 50.0).abs() < 1e-9);
    }

    #[test]
    fn interval_totals_equal_sum_of_intervals() {
        let ground = GroundProfile::new(&[(0.0, 11.0), (100.0, 9.0)]).unwrap();
        let q = earthworks(
            &flat_profile(10.0, 100.0),
            &ground,
            &TemplateSchedule::new(&[(0.0, template())]).unwrap(),
            10.0,
        )
        .unwrap();
        let cut: f64 = q.intervals.iter().map(|i| i.cut_m3).sum();
        let fill: f64 = q.intervals.iter().map(|i| i.fill_m3).sum();
        assert!((q.total_cut_m3 - cut).abs() < 1e-9);
        assert!((q.total_fill_m3 - fill).abs() < 1e-9);
        assert!(q.total_cut_m3 > 0.0 && q.total_fill_m3 > 0.0);
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        assert!(SectionTemplate::new(0, 3.5, 1.0, 2.0, 2.0).is_err());
        assert!(SectionTemplate::new(2, 1.0, 1.0, 2.0, 2.0).is_err());
        assert!(TemplateSchedule::new(&[(5.0, template())]).is_err());
        assert!(GroundProfile::new(&[(0.0, 1.0), (0.0, 2.0)]).is_err());
        let r = earthworks(
            &flat_profile(10.0, 10.0),
            &flat_ground(10.0, 10.0),
            &TemplateSchedule::new(&[(0.0, template())]).unwrap(),
            0.0,
        );
        assert!(matches!(r, Err(LinearError::Validation(_))));
    }
}
