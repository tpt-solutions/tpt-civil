//! Cross-section templates and their schedule along chainage.
//!
//! A template is a level formation of width W (lanes plus shoulders) with side batters.
//! Batters are horizontal distance per unit vertical (2.0 means 1V:2H). For a depth `d`
//! between existing ground and design at the centreline, with the ground taken as level
//! across the section, the section area is
//!     cut  (d > 0):  W d + s_cut  d^2     (two sides, each s d^2 / 2)
//!     fill (d < 0):  W |d| + s_fill d^2
//! The level-ground assumption is a known simplification: cross-fall and side slopes of the
//! existing ground are not modelled.

use tpt_civil_core::validate::check_range;

use crate::LinearError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionTemplate {
    pub lanes: u32,
    pub lane_width_m: f64,
    pub shoulder_m: f64,
    pub cut_batter_h_per_v: f64,
    pub fill_batter_h_per_v: f64,
}

impl SectionTemplate {
    pub fn new(
        lanes: u32,
        lane_width_m: f64,
        shoulder_m: f64,
        cut_batter_h_per_v: f64,
        fill_batter_h_per_v: f64,
    ) -> Result<Self, LinearError> {
        if !(1..=8).contains(&lanes) {
            return Err(LinearError::Geometry(format!(
                "lanes must be 1 to 8; got {lanes}"
            )));
        }
        check_range("lane_width_m", lane_width_m, 2.0, 5.0)?;
        check_range("shoulder_m", shoulder_m, 0.0, 5.0)?;
        check_range("cut_batter_h_per_v", cut_batter_h_per_v, 0.5, 4.0)?;
        check_range("fill_batter_h_per_v", fill_batter_h_per_v, 0.5, 4.0)?;
        Ok(SectionTemplate {
            lanes,
            lane_width_m,
            shoulder_m,
            cut_batter_h_per_v,
            fill_batter_h_per_v,
        })
    }

    /// Formation width: all lanes plus both shoulders.
    pub fn formation_width_m(&self) -> f64 {
        self.lanes as f64 * self.lane_width_m + 2.0 * self.shoulder_m
    }

    /// Cut area for a depth (positive = cut). Zero when there is no cut.
    pub fn cut_area_m2(&self, depth_m: f64) -> f64 {
        if depth_m <= 0.0 {
            return 0.0;
        }
        self.formation_width_m() * depth_m + self.cut_batter_h_per_v * depth_m * depth_m
    }

    /// Fill area for a depth (negative = fill). Zero when there is no fill.
    pub fn fill_area_m2(&self, depth_m: f64) -> f64 {
        if depth_m >= 0.0 {
            return 0.0;
        }
        let h = -depth_m;
        self.formation_width_m() * h + self.fill_batter_h_per_v * h * h
    }
}

/// Templates that apply from a chainage onwards. The first segment starts at chainage 0.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateSchedule {
    segments: Vec<(f64, SectionTemplate)>,
}

impl TemplateSchedule {
    pub fn new(segments: &[(f64, SectionTemplate)]) -> Result<Self, LinearError> {
        if segments.is_empty() {
            return Err(LinearError::Geometry(
                "template schedule needs at least one template".into(),
            ));
        }
        if segments[0].0 != 0.0 {
            return Err(LinearError::Geometry(
                "the first template must start at chainage 0".into(),
            ));
        }
        for w in segments.windows(2) {
            if w[1].0 <= w[0].0 {
                return Err(LinearError::Geometry(
                    "template start chainages must strictly increase".into(),
                ));
            }
        }
        Ok(TemplateSchedule {
            segments: segments.to_vec(),
        })
    }

    /// The template in force at a chainage (a change applies from its start chainage on).
    pub fn template_at(&self, chainage_m: f64) -> &SectionTemplate {
        self.segments
            .iter()
            .rev()
            .find(|(start, _)| chainage_m >= *start)
            .map(|(_, t)| t)
            .unwrap_or(&self.segments[0].1)
    }
}
