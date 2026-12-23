# tpt-civil-network

Pipe networks and their hydraulics. The crate holds two graph types, one for drainage and one
for water supply, plus the pipe-sizing formulas for each.

Concept level. Sizes come from the formulas here and are not checked against a design code.

## What it provides

- **`Network`** (drainage): a directed, tree-like graph in which flow runs downstream. Each node
  has at most one outgoing link, and cycles are rejected. Nodes are stored upstream first.
  `accumulate_upstream(values)` sums a value from every node above each link, for example the
  catchment area that drains to each pipe. Cycles and falls are checked when the network is built.
- **`Tree`** (water supply): the same kind of graph but rooted at the reservoir and routed
  outward. `feed(node)`, `children(node)` and `subtree_sum(values)` support demand and headloss.
  `is_at_or_below(node, ancestor)` answers the routing questions.
- **`hydraulics`**:
  - Manning, full bore, for gravity pipes: `full_velocity_ms`, `full_capacity_m3s` and
    `smallest_diameter_for(flow, slope, n, catalogue_m)`, which returns the smallest diameter in
    the catalogue that carries the flow, or `None` if none does.
  - Hazen-Williams, for pressure mains: `hazen_williams_headloss_m`, `hazen_williams_gradient`,
    `hazen_williams_velocity_ms` and `smallest_water_main_for`.
- **`NetworkError`** for graph and sizing failures. Input range problems are reported as
  `ValidationError` from `tpt-civil-core`.

Manning sizing assumes full-bore flow. Partial flow and surcharge are not modelled.

## Using it

    [dependencies]
    tpt-civil-network = { path = "../../crates/tpt-civil-network" }

The library name is `tpt_civil_network`.

## Testing

    cargo test -p tpt-civil-network

## Related crates

- [apps/tpt-civil-drainage](../../apps/tpt-civil-drainage) uses `Network` and Manning sizing.
- [apps/tpt-civil-water-supply](../../apps/tpt-civil-water-supply) uses `Tree` and Hazen-Williams.
- [tpt-civil-core](../tpt-civil-core) for `ValidationError`.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
