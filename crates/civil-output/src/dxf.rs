//! Minimal DXF R2000 (AC1015) writer for closed polylines. Units: metres ($INSUNITS = 6).
//!
//! Hand-written rather than a dependency: the format needed here is small (spec 6).

use std::fmt::Write;

/// A closed polyline on a named layer. Points are (x, y) in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct DxfPolyline {
    pub layer: String,
    pub points: Vec<(f64, f64)>,
}

/// Build the DXF text. Output uses LF line endings and ends with EOF.
pub fn dxf_closed_polylines(polylines: &[DxfPolyline]) -> String {
    let mut s = String::new();
    push(&mut s, 0, "SECTION");
    push(&mut s, 2, "HEADER");
    push(&mut s, 9, "$ACADVER");
    push(&mut s, 1, "AC1015");
    push(&mut s, 9, "$INSUNITS");
    push(&mut s, 70, "6");
    push(&mut s, 9, "$MEASUREMENT");
    push(&mut s, 70, "1");
    push(&mut s, 0, "ENDSEC");

    push(&mut s, 0, "SECTION");
    push(&mut s, 2, "ENTITIES");
    for pl in polylines {
        push(&mut s, 0, "LWPOLYLINE");
        push(&mut s, 8, &pl.layer);
        push(&mut s, 90, &pl.points.len().to_string());
        push(&mut s, 70, "1"); // closed
        for (x, y) in &pl.points {
            push(&mut s, 10, &format!("{x}"));
            push(&mut s, 20, &format!("{y}"));
        }
    }
    push(&mut s, 0, "ENDSEC");
    push(&mut s, 0, "EOF");
    s
}

fn push(s: &mut String, code: u16, value: &str) {
    let _ = writeln!(s, "{code}\n{value}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_units_and_closed_polyline() {
        let out = dxf_closed_polylines(&[DxfPolyline {
            layer: "WALL-PROFILE".into(),
            points: vec![(0.0, 0.0), (1.8, 0.0), (1.8, 0.3), (0.0, 0.3)],
        }]);
        assert!(out.contains("$INSUNITS\n70\n6\n"));
        assert!(out.contains("LWPOLYLINE\n8\nWALL-PROFILE\n90\n4\n70\n1\n"));
        assert!(out.contains("10\n1.8\n20\n0.3\n"));
        assert!(out.ends_with("0\nEOF\n"));
    }
}
