# Input file schemas

One JSON Schema (draft 2020-12) per app, for the `--input` TOML file. An editor that understands
JSON Schema for TOML (for example Taplo, or Even Better TOML in VS Code) can use them to flag
unknown keys, wrong types and out-of-range numbers while you type.

| App | Schema |
|---|---|
| retaining wall | [tpt-civil-retaining-wall.input.schema.json](tpt-civil-retaining-wall.input.schema.json) |
| road | [tpt-civil-road.input.schema.json](tpt-civil-road.input.schema.json) |
| bridge | [tpt-civil-bridge.input.schema.json](tpt-civil-bridge.input.schema.json) |
| drainage | [tpt-civil-drainage.input.schema.json](tpt-civil-drainage.input.schema.json) |
| water supply | [tpt-civil-water-supply.input.schema.json](tpt-civil-water-supply.input.schema.json) |
| dam and culvert | [tpt-civil-dam-culvert.input.schema.json](tpt-civil-dam-culvert.input.schema.json) |
| tunnel | [tpt-civil-tunnel.input.schema.json](tpt-civil-tunnel.input.schema.json) |
| airfield | [tpt-civil-airfield.input.schema.json](tpt-civil-airfield.input.schema.json) |
| port | [tpt-civil-port.input.schema.json](tpt-civil-port.input.schema.json) |

Each schema lists every key the app's parser accepts (the parsers reject unknown keys), with
types, enumerations and numeric bounds. Each bound is copied from the code's own range check, and
the description names the rule.

## Using them in an editor

Associate each schema with the input files you write. In VS Code with the Even Better TOML
extension, add to `settings.json` (the path is relative to the workspace):

```json
"evenBetterToml.schema.associations": {
  "**/input*.toml": "./schemas/tpt-civil-road.input.schema.json"
}
```

The example uses a glob that matches every input file, so give each app its own pattern and
schema: the glob must match only that app's files, or a different app's file gets the wrong
schema. Taplo, the language server behind the extension, reads the same association. The repo does not ship editor settings. The
association above was not tested in an editor; check the first file you open.

## What the schema does not cover

Some rules depend on more than one field, or on the standards profile, so a JSON Schema cannot
state them. The descriptions say so, and the program still enforces them:

- Pile spacing against deck size (port), fsl above foundation (dam), chainage order and
  alignment-length matching (road and tunnel), horseshoe height against width (tunnel).
- Per-type bridge span limits, which come from the standards profile (`span_min_m`, `span_max_m`).
- Pipe and culvert sizing limits, which can reject a value inside the schema range (water supply
  demand, drainage area, culvert flow).
- Placeholder layer thicknesses at high CBR (airfield).

## How the schemas were checked

- Every schema is valid draft 2020-12, and every `input-template.toml` validates against its schema.
- For each bounded field, the app's binary was run with the bound and just outside it, using the
  template as the base. Where the program and schema disagree, the cause is one of the cases
  above: a cross-field rule, a per-type or profile limit, or a gap listed here.
