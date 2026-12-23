//! Minimal PDF writer for text reports (A4, Helvetica and Helvetica-Bold, WinAnsi encoding).
//!
//! No external dependency and no embedded fonts. Text is limited to ASCII, plus the few
//! WinAnsi characters mapped in `encode_text`. Lines paginate automatically.

const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const MARGIN: f32 = 50.0;

/// One line of report text.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfLine {
    pub text: String,
    pub size: f32,
    pub bold: bool,
    /// Extra space below the line, in points.
    pub gap_after: f32,
}

impl PdfLine {
    pub fn text(text: impl Into<String>) -> Self {
        PdfLine {
            text: text.into(),
            size: 10.0,
            bold: false,
            gap_after: 0.0,
        }
    }

    pub fn heading(text: impl Into<String>) -> Self {
        PdfLine {
            text: text.into(),
            size: 13.0,
            bold: true,
            gap_after: 4.0,
        }
    }

    pub fn gap(mut self, points: f32) -> Self {
        self.gap_after = points;
        self
    }
}

/// Render the lines as a complete PDF document.
pub fn text_pdf(lines: &[PdfLine]) -> Vec<u8> {
    // Lay out: pages of content-stream strings.
    let mut pages: Vec<String> = vec![String::new()];
    let mut y = PAGE_H - MARGIN;
    for line in lines {
        let advance = line.size * 1.35;
        if y - advance < MARGIN {
            pages.push(String::new());
            y = PAGE_H - MARGIN;
        }
        y -= advance;
        let font = if line.bold { "F2" } else { "F1" };
        // `pages` starts with one page and only grows, so there is always a last page.
        if let Some(page) = pages.last_mut() {
            page.push_str(&format!(
                "BT /{font} {size} Tf 1 0 0 1 {x} {y:.2} Tm ({text}) Tj ET\n",
                size = line.size,
                x = MARGIN,
                y = y,
                text = encode_text(&line.text),
            ));
        }
        y -= line.gap_after;
    }

    // Objects: 1 catalog, 2 pages, 3 Helvetica, 4 Helvetica-Bold, then (page, content) pairs.
    let n_pages = pages.len();
    let mut objects: Vec<String> = Vec::new();
    let kids: Vec<String> = (0..n_pages).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".into());
    objects.push(format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        n_pages
    ));
    objects.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
    );
    objects.push(
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
    );
    for (i, content) in pages.iter().enumerate() {
        let content_id = 6 + 2 * i;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W} {PAGE_H}] \
             /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}endstream",
            content.len(),
            content
        ));
    }

    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (i, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{}\nendobj\n", i + 1, body).as_bytes());
    }
    let xref_at = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    out.extend_from_slice(b"0000000000 65535 f \n");
    for off in offsets {
        out.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref_at
        )
        .as_bytes(),
    );
    out
}

/// Escape for a PDF literal string and map to WinAnsi bytes (as octal escapes where needed).
/// Output is always ASCII.
pub fn encode_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            ' '..='~' => out.push(c),
            '²' => out.push_str("\\262"),
            '³' => out.push_str("\\263"),
            '°' => out.push_str("\\260"),
            '–' | '—' => out.push('-'),
            _ => out.push('?'),
        }
    }
    out
}

/// Longest line that fits the text width at 10 pt Helvetica (about 5 pt a character).
const WRAP_CHARS: usize = 92;

/// Render a plain-text report as a PDF, one A4 page run after another.
///
/// The first non-empty line is the title. A line that starts at the margin and ends with ":" is
/// a section heading (bold). Longer lines wrap at spaces, keeping their indent. This is what
/// every app's `--format pdf` uses, so each app's PDF carries the same text as its text report,
/// including the "Not checked" list.
pub fn text_report_pdf(text: &str) -> Vec<u8> {
    let mut lines: Vec<PdfLine> = Vec::new();
    let mut titled = false;
    for raw in text.lines() {
        if raw.trim().is_empty() {
            lines.push(PdfLine::text("").gap(4.0));
            continue;
        }
        if !titled {
            titled = true;
            lines.push(PdfLine::heading(raw.trim_end()));
            continue;
        }
        let indent: String = raw.chars().take_while(|c| *c == ' ').collect();
        let bold = !raw.starts_with(' ') && raw.trim_end().ends_with(':');
        for (n, part) in wrap(raw.trim(), WRAP_CHARS - indent.len())
            .into_iter()
            .enumerate()
        {
            let text = if n == 0 {
                format!("{indent}{part}")
            } else {
                format!("{indent}  {part}")
            };
            let mut line = PdfLine::text(text);
            line.bold = bold;
            lines.push(line);
        }
    }
    text_pdf(&lines)
}

/// Split `line` into pieces of at most `width` characters, breaking at spaces where possible.
fn wrap(line: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while rest.chars().count() > width {
        let cut = rest
            .char_indices()
            .take(width + 1)
            .filter(|(_, c)| *c == ' ')
            .map(|(i, _)| i)
            .last()
            .filter(|&i| i > 0)
            .unwrap_or_else(|| {
                rest.char_indices()
                    .nth(width)
                    .map(|(i, _)| i)
                    .unwrap_or(rest.len())
            });
        out.push(rest[..cut].trim_end().to_string());
        rest = rest[cut..].trim_start_matches(' ');
    }
    out.push(rest.to_string());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_delimiters_and_maps_superscripts() {
        assert_eq!(encode_text("m² (a)\\b"), "m\\262 \\(a\\)\\\\b");
        assert_eq!(encode_text("é"), "?");
    }

    #[test]
    fn produces_a_well_formed_single_page_document() {
        let bytes = text_pdf(&[
            PdfLine::heading("Title"),
            PdfLine::text("Body (x)").gap(6.0),
        ]);
        // The binary comment line in the header is not UTF-8, so search bytes, not str.
        let find = |needle: &[u8]| bytes.windows(needle.len()).rposition(|w| w == needle);
        assert!(bytes.starts_with(b"%PDF-1.4"));
        assert!(find(b"/Count 1 >>").is_some());
        assert!(find(b"(Body \\(x\\)) Tj").is_some());
        assert!(bytes.ends_with(b"%%EOF\n"));
        // The startxref value must point at the xref keyword.
        let at = find(b"startxref\n").unwrap() + b"startxref\n".len();
        let digits: String = bytes[at..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .map(|&b| b as char)
            .collect();
        let offset: usize = digits.parse().unwrap();
        assert!(bytes[offset..].starts_with(b"xref\n"));
    }

    #[test]
    fn paginates_long_content() {
        let lines: Vec<PdfLine> = (0..200)
            .map(|i| PdfLine::text(format!("line {i}")))
            .collect();
        let s = String::from_utf8_lossy(&text_pdf(&lines)).into_owned();
        assert!(s.contains("/Count 4 >>")); // 54 lines fit per A4 page at 10 pt
    }

    #[test]
    fn report_text_becomes_a_pdf_with_headings_and_wrapping() {
        let long = format!("  {}", "word ".repeat(60));
        let text = format!("Title line\n\nInputs:\n{long}\nNot checked:\n  nothing\n");
        let bytes = text_report_pdf(&text);
        let s = String::from_utf8_lossy(&bytes).into_owned();
        assert!(s.starts_with("%PDF-1.4"));
        assert!(s.contains("(Title line) Tj"));
        assert!(s.contains("/F2 13 Tf")); // the title is a heading
        assert!(s.contains("/F2 10 Tf 1 0 0 1 50 ")); // section lines are bold
                                                      // The 300-character paragraph wraps onto several lines rather than one overlong line.
        assert!(s.matches("word").count() >= 4);
    }

    #[test]
    fn wrap_breaks_at_spaces_and_keeps_long_words_whole_enough() {
        assert_eq!(wrap("aaa bbb ccc", 7), vec!["aaa bbb", "ccc"]);
        let parts = wrap(&"x".repeat(10), 4);
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.chars().count() <= 4));
    }
}
