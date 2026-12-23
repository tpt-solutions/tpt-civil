# Glossary, and what tpt-civil is not

For people new to the tool: estimators, planners, students, and reviewers. The terms are the ones
the reports use.

## What tpt-civil is not

- **Not a design tool.** It gives concept-level sizes and quantities, to compare options and plan
  cost. A qualified engineer must design, check and sign off the work.
- **Not a price.** Rates are indicative placeholders until a region profile holds dated, sourced
  rates. The NZ example profile is one region's example, not a tender basis. The default profile is generic placeholders.
- **Not complete.** Every report has a "Not checked" list: what the model leaves out. Read it
  before you use a number.
- **Not checked by a standard.** The standards values are only as good as their sources and review
  dates. `civil profile status` shows which values are reviewed.

## Terms

**Asset.** One kind of civil work the tool models: a retaining wall, a road, a bridge, and so on.
Each asset is an *app* in the command line (`road`, `bridge`, and so on).

**BOQ (bill of quantities).** The list of items, quantities, rates and costs that the estimate is
built from. "Indicative" means it is not a tender quantity.

**Concept-level.** Good enough to choose between options and to see the order of cost. Not good
enough to build from.

**Chainage.** The distance along a road, tunnel or pipe line, in metres, from its start. A
corridor uses chainage to say where each component sits.

**Corridor.** Several assets on one stretch, for example a road, a bridge and a culvert, and the
total of their BOQs. See the [cookbook](cookbook.md#run-a-corridor).

**Design basis.** A short code (a SHA-256 hash) printed at the end of each report. It changes when
anything that decides the report changes: the inputs, the standards, the report date, or the tool
version. The same design basis means the same report.

**Golden file.** A saved reference output that a test compares with. It changes only when someone
decides the change is right, and the reason is written in the issue.

**Input file.** The TOML file an app reads (`--input FILE`). Missing keys take the reference values.
Start one with `civil new APP`.

**Objective.** The number a sweep or a tornado chart is measured by, for example `boq.total`.

**Owner.** The person or role responsible for a standards value. Recorded in the profile, shown by
`civil profile status`.

**Placeholder.** A value that is a stand-in, not a sourced number. Reports and `civil profile
status` mark them.

**Pareto set.** In a sweep, the runs that no other run beats on every objective at once. The
trade-off set.

**Profile (region profile, standards profile).** A file of values with their sources, clauses and
review dates. The code does not change by region; the profile does. See
[regions.md](regions.md).

**Review date.** The date a value was last checked against its source. Older than 12 months it is
flagged. Empty means not yet reviewed.

**Sensitivity (tornado).** How much the answer moves when one input moves from its low value to its
high value. `civil tornado` ranks the inputs by that movement.

**Sweep.** Running an app for many values of one or two inputs, to see how the answer changes.

**Not checked list.** The part of every report that says what the model does not check.

**Standards value.** One number in a profile, with its unit, source, clause, review date and owner.
