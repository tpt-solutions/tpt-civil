# Reviewer sign-off

Use this page to record that someone checked a tpt-civil report before it was used. The tool gives
concept-level numbers; a reviewer decides whether they are fit for the purpose. Copy the block
below into the issue, the document or the file that carries the report, and fill it in.

---

## Report under review

- Asset and input file: `____________________`
- Report file, and its design basis line (copy it exactly): `____________________`
- Standards profile (file name and version, or "reference"): `____________________`
- Report date (`--as-of`): `____________________`
- Tool version (`civil --version`, or the commit): `____________________`

## What was checked

For each line, write "checked", "not applicable", or the reason it is open.

- [ ] The inputs match the site, the scope and the brief (for example length, height, loads, flows).
- [ ] Every input is inside the documented range, and no value is a placeholder you did not decide
      to accept.
- [ ] The standards values used are reviewed (`civil profile status` shows no "not reviewed" or
      "over 12 months" lines for the values that matter), and each has an owner.
- [ ] The **Not checked** list in the report has been read. Each item is either covered by another
      check or stated as out of scope for this use.
- [ ] The BOQ lines are the ones the scope needs, and the totals are what the lines add up to.
- [ ] The units are right (metres, m3, kPa, and the currency label).
- [ ] The caveat text is the current release's text (see the release checklist).

## Limits of this sign-off

Say what this review does not cover, for example "no check of the geotechnical assumptions" or
"rates not updated since the 2026 review".

## Decision

- [ ] Fit for the stated purpose (option comparison, cost planning, or other): `____________________`
- [ ] Not fit for use until: `____________________`

Reviewer: `____________________`  Role: `____________________`  Date: `____________________`
