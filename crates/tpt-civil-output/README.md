# tpt-civil-output

Writers for the files the apps produce, and a harness that checks report output against
committed reference files. Every writer is dependency-free apart from the `csv` crate, which is
under the MIT or Unlicense terms allowed by the licence policy.

## What it provides

- **`csv_table`**: a table of headers and rows as CSV text. Used for bills of quantities.
- **`pdf`**: a plain text PDF writer. It uses Helvetica, embeds no fonts, and paginates
  automatically. `PdfLine` is a line of text or a heading, with an optional vertical gap. Reports
  put the concept-level caveat and the "not checked" list on the first page. The writer does text
  only: no images and no tables yet. `encode_text` escapes text for a PDF literal string and maps
  it to WinAnsi bytes, so the output is always ASCII.
- **`dxf`**: a hand-written DXF R2000 subset. `DxfPolyline` and `dxf_closed_polylines` write
  closed `LWPOLYLINE` entities, with units in metres (`$INSUNITS`).
- **`xlsx`**: a dependency-free XLSX writer (a stored zip with inline strings). `Sheet` and `Cell`
  describe the sheets, and `workbook_bytes(sheets)` produces the file. The output has been
  checked with `unzip -t`, but it has not yet been opened in Excel.
- **`golden`**: compares an output with a committed reference JSON file with `check_golden` or
  `assert_golden`. Reference files are rewritten only when the `TPT_UPDATE_GOLDEN` environment
  variable is set to `1` (`UPDATE_ENV`). Every change to a golden file needs an explanation in
  the pull request.

Errors are `OutputError` and `GoldenError`.

## Using it

    [dependencies]
    tpt-civil-output = { path = "../../crates/tpt-civil-output" }

The library name is `tpt_civil_output`.

## Testing

    cargo test -p tpt-civil-output

To regenerate the golden files after a deliberate change:

    TPT_UPDATE_GOLDEN=1 cargo test --workspace

## Related crates

- [tpt-civil-boq](../tpt-civil-boq) supplies the bill of quantities that CSV and XLSX carry.
- Every app under [apps/](../../apps/) writes its reports through this crate.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
