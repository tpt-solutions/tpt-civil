//! CSV table writer.

use crate::OutputError;

/// Write a header row and data rows as CSV (RFC 4180 quoting, LF line endings).
pub fn csv_table(headers: &[&str], rows: &[Vec<String>]) -> Result<String, OutputError> {
    let mut writer = csv::WriterBuilder::new()
        .terminator(csv::Terminator::Any(b'\n'))
        .from_writer(Vec::new());
    writer.write_record(headers)?;
    for row in rows {
        writer.write_record(row)?;
    }
    let bytes = writer.into_inner().map_err(|e| e.into_error())?;
    Ok(String::from_utf8(bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_fields_with_commas_and_quotes() {
        let out = csv_table(
            &["item", "cost"],
            &[
                vec!["Concrete, N32".into(), "1,234.50".into()],
                vec!["Say \"hi\"".into(), "0".into()],
            ],
        )
        .unwrap();
        assert_eq!(
            out,
            "item,cost\n\"Concrete, N32\",\"1,234.50\"\n\"Say \"\"hi\"\"\",0\n"
        );
    }
}
