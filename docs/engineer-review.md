# Engineer review: replacing the default values

Every app runs on the bundled default values until an engineer supplies a better profile. The
defaults are the project assumptions listed in [engineering-placeholders.md](engineering-placeholders.md).
Nothing in a default profile is checked, and reports say so.

This page is for the engineer. It says how to supply values, how the tool shows what has been
reviewed, and what the owner approves.

## What a report says now

Each report has a warning line for the profile's review state:

    ! engineering values: 0 of 47 reviewed; the rest are project assumptions, not checked against a source (see docs/engineering-placeholders.md)

It goes away when every non-rate value in the profile has a `date_checked`. Rate warnings are
listed after it, as before. The design basis stamp changes with the profile, so a report can be
tied to the exact values it used.

## Options for supplying values

Pick one. The first needs no code change.

1. **A profile file, run from the CLI.** Create the `profiles/` folder first. Then copy the default profile (`generic-si.toml`), or write a new one with:

       civil init-region --region NZ --currency NZD --tax-label "ex GST" --app dam-culvert --out profiles/dam-culvert-eng.toml

   or copy `apps/tpt-civil-<app>/data/generic-si.toml` (or the NZ example, `reference-nz.toml`) to `profiles/`. Then run an app with
   `--standards profiles/dam-culvert-eng.toml`.

2. **The web page.** The page has a profile box with a file picker (`profile-file`). The engineer
   loads the file there, and the run uses it. Nothing is saved on the server.

Keep engineer profiles in a `profiles/` folder, not in `apps/*/data/`. The bundled defaults stay
as they are, so the golden outputs and the default reports do not change when an engineer works.

## Steps for each value

For every value the engineer changes, fill in all four provenance fields:

- `value` and `unit`
- `source`: the document, edition and table, for example "FHWA HDS-5, Table 17, circular"
- `clause`: the clause or table, and any note
- `date_checked`: the date the engineer checked it, `YYYY-MM-DD`

Then check the file:

    civil profile status profiles/dam-culvert-eng.toml --app dam-culvert
    civil profile check profiles/dam-culvert-eng.toml --app dam-culvert --strict

`profile status` lists each value as reviewed, placeholder or over 12 months old. `profile check`
fails on missing keys, bad provenance and review dates over 12 months old.

A value is reviewed when `date_checked` is set. Keep `source` honest: if the value is still a
project choice, say so in `source`, even if the date is set.

## Adopting values into the defaults

Do not edit the bundled defaults in place without the owner's approval. The steps are in
[standards-update.md](standards-update.md): change the TOML, run the tests, regenerate the golden
files for that app only, and commit the change with the source in the message. Use
[reviewer-signoff.md](reviewer-signoff.md) to record the engineer's name, date and profile version.

## What the profile does not cover

- **Road pavement, shoulders and batters** are inputs in
  `apps/tpt-civil-road/data/input-template.toml`, not profile values. The engineer supplies them
  with `--input FILE`, using the same keys as the template.
- **Rates** are in the profile (`rate_*`). They still need a dated source, and the rate warning
  stays until one is set.
- **Model method.** A profile changes values, not the method. The culvert inlet model is the
  simplified weir/orifice model (see the culvert entry in
  [engineering-placeholders.md](engineering-placeholders.md)). Changing the method is a code change.

## Checklist for the engineer

- [ ] Each changed value has `source`, `clause` and `date_checked`.
- [ ] `civil profile check` shows no errors for each app used. Warnings remain for values not yet reviewed, and `--strict` fails until they are all reviewed.
- [ ] A test run with `--standards` shows the engineering warning count going down.
- [ ] The reviewer sign-off is recorded.
- [ ] The owner has approved any change to the bundled defaults.
