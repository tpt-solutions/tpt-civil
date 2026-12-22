//! Pareto front for multi-objective option comparison (spec 4.5).
//!
//! An option is on the front when no other option is at least as good on every
//! objective and strictly better on one. Port of `packages/core/src/ParetoFront.js`.

use crate::ValidationError;

/// Whether an objective is minimised or maximised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sense {
    Min,
    Max,
}

/// True when `a` dominates `b`: no worse on every objective and strictly better on at least one.
///
/// Both slices must have one value per objective, all finite. Lengths are not checked here;
/// use [`pareto_front`], which checks them.
pub fn dominates(a: &[f64], b: &[f64], senses: &[Sense]) -> bool {
    let mut strictly_better = false;
    for ((&x, &y), sense) in a.iter().zip(b).zip(senses) {
        let (better, worse) = match sense {
            Sense::Min => (x < y, x > y),
            Sense::Max => (x > y, x < y),
        };
        if worse {
            return false;
        }
        if better {
            strictly_better = true;
        }
    }
    strictly_better
}

/// For each point, `true` when it is on the front. Output is in input order.
pub fn pareto_front(points: &[Vec<f64>], senses: &[Sense]) -> Result<Vec<bool>, ValidationError> {
    for p in points {
        if p.len() != senses.len() {
            return Err(ValidationError::ObjectiveCount {
                expected: senses.len(),
                found: p.len(),
            });
        }
        for &v in p {
            if !v.is_finite() {
                return Err(ValidationError::NotFinite {
                    field: "objective",
                    value: v,
                });
            }
        }
    }
    Ok(points
        .iter()
        .enumerate()
        .map(|(i, point)| {
            !points
                .iter()
                .enumerate()
                .any(|(j, other)| j != i && dominates(other, point, senses))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominance_requires_no_worse_and_one_better() {
        let s = [Sense::Min, Sense::Min];
        assert!(dominates(&[1.0, 1.0], &[2.0, 2.0], &s));
        assert!(dominates(&[1.0, 2.0], &[2.0, 2.0], &s));
        // Equal points do not dominate each other.
        assert!(!dominates(&[2.0, 2.0], &[2.0, 2.0], &s));
        // Trade-off: neither dominates.
        assert!(!dominates(&[1.0, 3.0], &[2.0, 2.0], &s));
        assert!(!dominates(&[2.0, 2.0], &[1.0, 3.0], &s));
    }

    #[test]
    fn max_sense_reverses_the_comparison() {
        let s = [Sense::Max];
        assert!(dominates(&[5.0], &[3.0], &s));
        assert!(!dominates(&[3.0], &[5.0], &s));
    }

    #[test]
    fn front_marks_non_dominated_points_in_input_order() {
        // Cost (min) against carbon (min).
        let points = vec![
            vec![10.0, 5.0],  // on front
            vec![8.0, 9.0],   // on front
            vec![12.0, 12.0], // dominated by both
            vec![10.0, 6.0],  // dominated by (10, 5)
            vec![7.0, 9.0],   // dominates (8, 9): (8,9) is off the front
        ];
        let flags = pareto_front(&points, &[Sense::Min, Sense::Min]).unwrap();
        assert_eq!(flags, vec![true, false, false, false, true]);
    }

    #[test]
    fn single_point_is_on_the_front() {
        assert_eq!(
            pareto_front(&[vec![1.0, 2.0]], &[Sense::Min, Sense::Max]).unwrap(),
            vec![true]
        );
    }

    #[test]
    fn rejects_wrong_objective_count_and_non_finite() {
        let err = pareto_front(&[vec![1.0]], &[Sense::Min, Sense::Min]).unwrap_err();
        assert_eq!(
            err,
            ValidationError::ObjectiveCount {
                expected: 2,
                found: 1
            }
        );
        assert!(pareto_front(&[vec![f64::NAN, 1.0]], &[Sense::Min, Sense::Min]).is_err());
    }
}
