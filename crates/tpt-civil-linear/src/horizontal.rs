//! Horizontal alignment: a sequence of tangents and circular curves (spec Phase 2).
//!
//! Headings are in degrees, measured counterclockwise from +x (east). A curve deflection is
//! positive to the left (counterclockwise) and negative to the right. Chainage is the distance
//! along the alignment from its start.

use tpt_civil_core::validate::check_range;

use crate::LinearError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x_m: f64,
    pub y_m: f64,
}

/// One element of the alignment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Element {
    /// Straight, `length_m` long.
    Tangent { length_m: f64 },
    /// Circular arc of `radius_m`, turning by `deflection_deg` (positive left).
    Curve { radius_m: f64, deflection_deg: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Segment {
    start_chainage_m: f64,
    length_m: f64,
    start: Point,
    start_heading_rad: f64,
    element: Element,
}

/// A checked alignment with precomputed segment starts.
#[derive(Debug, Clone, PartialEq)]
pub struct Alignment {
    segments: Vec<Segment>,
    total_length_m: f64,
    end: Point,
    end_heading_deg: f64,
}

/// Limits for curves: a radius below 5 m or a deflection of 180 degrees or more is rejected.
pub const MIN_RADIUS_M: f64 = 5.0;
pub const MAX_RADIUS_M: f64 = 100_000.0;

impl Alignment {
    /// Build an alignment. Rejects empty input, non-finite numbers, zero-length tangents,
    /// radii outside the limits, and deflections of zero or 180 degrees or more.
    pub fn new(
        start: Point,
        start_heading_deg: f64,
        elements: &[Element],
    ) -> Result<Self, LinearError> {
        if elements.is_empty() {
            return Err(LinearError::Geometry(
                "alignment needs at least one element".into(),
            ));
        }
        check_finite("start_x_m", start.x_m)?;
        check_finite("start_y_m", start.y_m)?;
        check_finite("start_heading_deg", start_heading_deg)?;

        let mut segments = Vec::with_capacity(elements.len());
        let mut chainage = 0.0;
        let mut p = start;
        let mut heading = start_heading_deg.to_radians();
        for &element in elements {
            let length = match element {
                Element::Tangent { length_m } => {
                    check_range("tangent_length_m", length_m, f64::MIN_POSITIVE, 1.0e7)?;
                    length_m
                }
                Element::Curve {
                    radius_m,
                    deflection_deg,
                } => {
                    check_range("radius_m", radius_m, MIN_RADIUS_M, MAX_RADIUS_M)?;
                    check_range("deflection_deg", deflection_deg, -179.999, 179.999)?;
                    if deflection_deg == 0.0 {
                        return Err(LinearError::Geometry(
                            "curve deflection must not be zero".into(),
                        ));
                    }
                    radius_m * deflection_deg.abs().to_radians()
                }
            };
            segments.push(Segment {
                start_chainage_m: chainage,
                length_m: length,
                start: p,
                start_heading_rad: heading,
                element,
            });
            let (end_p, end_heading) = advance(p, heading, element, length);
            p = end_p;
            heading = end_heading;
            chainage += length;
        }
        Ok(Alignment {
            segments,
            total_length_m: chainage,
            end: p,
            end_heading_deg: heading.to_degrees(),
        })
    }

    pub fn length_m(&self) -> f64 {
        self.total_length_m
    }

    pub fn end_point(&self) -> Point {
        self.end
    }

    pub fn end_heading_deg(&self) -> f64 {
        self.end_heading_deg
    }

    /// Point and heading (degrees) at a chainage. Chainages outside the alignment are errors.
    pub fn point_at(&self, chainage_m: f64) -> Result<(Point, f64), LinearError> {
        check_finite("chainage_m", chainage_m)?;
        if chainage_m < -1e-9 || chainage_m > self.total_length_m + 1e-9 {
            return Err(LinearError::OutOfRange {
                what: "chainage_m",
                value: chainage_m,
                min: 0.0,
                max: self.total_length_m,
            });
        }
        let s = chainage_m.clamp(0.0, self.total_length_m);
        // Last segment whose start is at or before s.
        let seg = self
            .segments
            .iter()
            .rev()
            .find(|seg| seg.start_chainage_m <= s)
            .unwrap_or(&self.segments[0]);
        let d = s - seg.start_chainage_m;
        let (p, h) = advance(seg.start, seg.start_heading_rad, seg.element, d);
        Ok((p, h.to_degrees()))
    }
}

/// Move `distance` along an element that starts at `p` with heading `h` (radians).
/// Returns the new point and heading.
fn advance(p: Point, h: f64, element: Element, distance: f64) -> (Point, f64) {
    match element {
        Element::Tangent { .. } => (
            Point {
                x_m: p.x_m + distance * h.cos(),
                y_m: p.y_m + distance * h.sin(),
            },
            h,
        ),
        Element::Curve {
            radius_m,
            deflection_deg,
        } => {
            // sigma = +1 for a left turn, -1 for a right turn.
            let sigma = if deflection_deg > 0.0 { 1.0 } else { -1.0 };
            let turn = sigma * distance / radius_m;
            let h_end = h + turn;
            let x = p.x_m + sigma * radius_m * (h_end.sin() - h.sin());
            let y = p.y_m + sigma * radius_m * (h.cos() - h_end.cos());
            (Point { x_m: x, y_m: y }, h_end)
        }
    }
}

fn check_finite(field: &'static str, value: f64) -> Result<(), LinearError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(LinearError::Geometry(format!(
            "{field} must be finite; got {value}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn origin() -> Point {
        Point { x_m: 0.0, y_m: 0.0 }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn straight_alignment_is_a_line() {
        let a = Alignment::new(origin(), 0.0, &[Element::Tangent { length_m: 100.0 }]).unwrap();
        assert!(close(a.length_m(), 100.0));
        let (p, h) = a.point_at(40.0).unwrap();
        assert!(close(p.x_m, 40.0) && close(p.y_m, 0.0) && close(h, 0.0));
    }

    #[test]
    fn ninety_degree_left_curve_ends_at_the_expected_point() {
        // Heading east, turn left 90 deg on R = 10: arc from (0,0) ends at (10, 10), heading north.
        let a = Alignment::new(
            origin(),
            0.0,
            &[Element::Curve {
                radius_m: 10.0,
                deflection_deg: 90.0,
            }],
        )
        .unwrap();
        assert!(close(a.length_m(), 10.0 * PI / 2.0));
        let e = a.end_point();
        assert!(close(e.x_m, 10.0) && close(e.y_m, 10.0), "end was {e:?}");
        assert!(close(a.end_heading_deg(), 90.0));
    }

    #[test]
    fn right_curve_turns_the_other_way() {
        let a = Alignment::new(
            origin(),
            0.0,
            &[Element::Curve {
                radius_m: 10.0,
                deflection_deg: -90.0,
            }],
        )
        .unwrap();
        let e = a.end_point();
        assert!(close(e.x_m, 10.0) && close(e.y_m, -10.0), "end was {e:?}");
        assert!(close(a.end_heading_deg(), -90.0));
    }

    #[test]
    fn tangent_curve_tangent_chains_coordinates() {
        let a = Alignment::new(
            origin(),
            0.0,
            &[
                Element::Tangent { length_m: 50.0 },
                Element::Curve {
                    radius_m: 10.0,
                    deflection_deg: 90.0,
                },
                Element::Tangent { length_m: 20.0 },
            ],
        )
        .unwrap();
        // After 50 east, a 90 degree left arc to (60, 10) heading north, then 20 north.
        let e = a.end_point();
        assert!(close(e.x_m, 60.0) && close(e.y_m, 30.0), "end was {e:?}");
        // Chainage 50 is the start of the curve.
        let (p, _) = a.point_at(50.0).unwrap();
        assert!(close(p.x_m, 50.0) && close(p.y_m, 0.0));
    }

    #[test]
    fn point_at_is_continuous_across_element_joins() {
        let a = Alignment::new(
            origin(),
            30.0,
            &[
                Element::Tangent { length_m: 25.0 },
                Element::Curve {
                    radius_m: 40.0,
                    deflection_deg: 35.0,
                },
                Element::Curve {
                    radius_m: 40.0,
                    deflection_deg: -20.0,
                },
            ],
        )
        .unwrap();
        let eps = 1e-6;
        let join = 25.0;
        let (before, _) = a.point_at(join - eps).unwrap();
        let (after, _) = a.point_at(join + eps).unwrap();
        assert!((before.x_m - after.x_m).hypot(before.y_m - after.y_m) < 1e-4);
    }

    #[test]
    fn rejects_bad_geometry_with_typed_errors() {
        assert!(Alignment::new(origin(), 0.0, &[]).is_err());
        assert!(Alignment::new(origin(), 0.0, &[Element::Tangent { length_m: 0.0 }]).is_err());
        assert!(matches!(
            Alignment::new(
                origin(),
                0.0,
                &[Element::Curve {
                    radius_m: 2.0,
                    deflection_deg: 30.0
                }]
            ),
            Err(LinearError::Validation(_))
        ));
        assert!(Alignment::new(
            origin(),
            0.0,
            &[Element::Curve {
                radius_m: 10.0,
                deflection_deg: 0.0
            }]
        )
        .is_err());
        assert!(Alignment::new(
            origin(),
            0.0,
            &[Element::Curve {
                radius_m: 10.0,
                deflection_deg: 200.0
            }]
        )
        .is_err());
        assert!(Alignment::new(
            Point {
                x_m: f64::NAN,
                y_m: 0.0
            },
            0.0,
            &[Element::Tangent { length_m: 1.0 }]
        )
        .is_err());
    }

    #[test]
    fn chainage_outside_the_alignment_is_an_error() {
        let a = Alignment::new(origin(), 0.0, &[Element::Tangent { length_m: 10.0 }]).unwrap();
        assert!(matches!(
            a.point_at(11.0),
            Err(LinearError::OutOfRange { .. })
        ));
        assert!(a.point_at(-1.0).is_err());
    }
}
