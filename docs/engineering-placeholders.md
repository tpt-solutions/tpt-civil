# Engineering placeholders

Every engineering value in the profiles, with its current value and what would replace it. The default profile is `generic-si.toml` in each app; the NZ example is `reference-nz.toml`. The values are the same in both.
Hand-maintained: there is no generator in the repo. Update this file with any change to the values
in `apps/tpt-civil-*/data/reference-nz.toml` (and the input templates listed below). On 2026-12-24 all
117 non-rate values in the reference profiles were compared with this file, and all match.

The defaults stay in place until an engineer supplies values. See [engineer-review.md](engineer-review.md) for how to supply a profile, and how reports show what has been reviewed.

**None of these values is checked.** They are rough, plausible numbers chosen so the models run and
the reports show sensible shapes. Each one is labelled `project assumption` with an empty
`date_checked`, so reports keep their "Not checked" list. Do not use a result for design, tender or
cost planning until the values below have been replaced from a cited source.

## What replaces them

| App | Replace with |
|---|---|
| Airfield pavement | Thicknesses from a cited design method, chosen by an airfield pavement engineer. Subgrade CBR and annual movements are inputs now, but they only scale the placeholder thicknesses by a placeholder rule. |
| Bridge | Loading basis and member rules from the NZTA Bridge Manual or AS 5100 (the loading files are reference only; loads do not drive quantities yet). |
| Dam, culvert and weir | FHWA HDS-5 for culvert inlet and outlet control, the Francis formula for weirs, and NZ Dam Safety Guidelines for embankments. |
| Drainage | The council stormwater code of practice (rainfall intensities, runoff coefficients, minimum pipe sizes and cover). |
| Port | Wharf and dredging design criteria from the port's own design basis. |
| Retaining wall | NZS 3101, AS/NZS 1170 and NZS 4203, applied by an engineer. |
| Road | Pavement design method and drainage rules from the road authority. |
| Tunnel | The lining and cover rules from the project's geotechnical and tunnelling basis (the lining rule is a placeholder). |
| Water supply | The council water supply code of practice (NZS 4404 where adopted): demand per capita, peak factor, fire flow, pressure limits, pump curves and storage. |

Rates (all `rate_*` values) are not listed here. They are rough 2026 NZD figures in each profile and
need a dated source before use; the stale-rate warning shows until one is entered.



## Review pass, 2026-12-24

This is a desk check of the placeholders against published sources where I could reach them. It is
not an engineering review, and no value below is marked as checked.

What was checked:
- Values: every non-rate value in the nine reference profiles matches the tables here.
- Rankine active coefficient at phi' = 30 deg: (1 - sin 30) / (1 + sin 30) = 0.333. Matches `active_earth_coefficient_ka`.
- Francis weir: Q = 1.84 (L - 0.1 n H) H^1.5 in SI, with 0.1 per contracted end. The code (`weir.rs`, `capacity_m3s`) uses the same form, and `cargo test -p tpt-civil-dam-culvert` passes. The 1.84 and 0.1 values are the textbook SI constants, not checked against a specific edition.

Problems found (to fix or to decide):
1. **Culvert inlet control does not match HDS-5 as written.** The `culvert_weir_cw` row gives Q = Cw D H^1.5 and says "check HDS-5". HDS-5 does not present unsubmerged inlet control in that form. It uses the K, M, c and Y regression coefficients (HDS-5 appendix, Table 17), with Ku = 1.811 in SI. The code (`apps/tpt-civil-dam-culvert/src/culvert.rs`, `inlet_headwater_m`) is a simple switch: weir flow Q = Cw D H^1.5 at low head, orifice flow above `culvert_transition_hd`. That is a generic weir/orifice model, not HDS-5. HDS-5 form 2 unsubmerged inlet control (the FHWA box culvert report, figure 14) is HW_i/D = K (Ku Q / (A D^0.5))^M, with Ku = 1.811 in SI, and K and M set per inlet shape in its Table 17. The exponent differs by shape (0.667 for the box culverts). **Done 2026-12-24:** the model is now labelled as the simplified weir/orifice model in the profiles, the `--explain` text and the module docs. The numbers are unchanged. Replacing it with the HDS-5 form needs the K and M table values, which an engineer must supply. Sources: [FHWA HDS-5, chapter 3](https://www.fhwa.dot.gov/publications/research/infrastructure/hydraulics/06138/chapt3.cfm) and the [HDS-5 appendix](https://www.fhwa.dot.gov/publications/research/infrastructure/hydraulics/06138/appendc.cfm). The K, M values for circular inlets were not retrieved from the FHWA PDF (the FHWA pages timed out on 2026-12-24).

Candidate HDS-5 inlet-control constants, from secondary sources only (not checked against the FHWA PDF, and not used in the code):

| Inlet (circular concrete) | K | M | c | Y | Where it was seen |
|---|---|---|---|---|---|
| Groove end, projecting | 0.0045 | 2.0 | 0.0317 | 0.69 | [LMNO Culvert Design Calculator](https://www.lmnoeng.com/Pipes/hds.php); [HDS-5 inlet control equations](https://plainwater.com/water/hds-5-inlet-control-equations/) |
| Groove end with headwall | 0.0018 | 2.0 | 0.0292 | 0.74 | same sources |

One calculator lists K = 0.0078 for the groove end with headwall. That value looks like the corrugated metal figure, so it should not be used without checking. Table numbers differ between sources, and none of them is Table 17 as the earlier note said. Check the FHWA PDF before citing a table. Source: [Hydraulic Design of Highway Culverts (2012 edition, scanned copy)](https://www.scribd.com/document/805813945/fhwa-culvert-hydraulics-hif12026-1-200).
2. **Drainage IDF.** The `idf_*` values are placeholders. The NZ source to use is NIWA's High Intensity Rainfall Design System (HIRDS v4), or the council's own IDF. Check the licence before commercial use: a search result says the HIRDS data is CC-BY-NC 4.0. NIWA merged into Earth Sciences New Zealand on 1 July 2025, so the hosting URL may have moved. Source: [HIRDS](https://www.niwa.co.nz/software/hirds).
3. **Same name, two meanings.** `max_velocity_ms` is 6.0 in the culvert profile and 2.5 in the water supply profile. The profiles are separate, so the numbers are not wrong, but the names are confusing in `--explain` and diff output. Renaming would change output keys, so it is left for a deliberate change.
4. **Road was missing from this table.** Its pavement layers, shoulder and batters are placeholders in `apps/tpt-civil-road/data/input-template.toml`. They are listed below.
5. **Header.** The old "generated from" line was wrong. There is no generator in the repo.

Not checked in this pass: the load factor 1.35 (AS/NZS 1170.0), the water supply limits and peak factor
(NZS 4404), the pump and fire-flow values, the dam slopes and crest, the bridge rules of thumb, and every
rate. These need an engineer with the clause in hand.

### Road (inputs, `apps/tpt-civil-road/data/input-template.toml`)

These are inputs in the template, not standards values. Rates are not listed here.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `layers.asphalt_mm` | 100.0 | mm | asphalt surfacing thickness, placeholder; set by the road authority's pavement design method |
| `layers.base_mm` | 250.0 | mm | granular base thickness, placeholder |
| `layers.subbase_mm` | 300.0 | mm | granular subbase thickness, placeholder |
| `shoulder_m` | 1.5 | m | shoulder width, placeholder |
| `cut_batter_h_per_v` / `fill_batter_h_per_v` | 2.0 | H:V | cut and fill batters, placeholder |

### Airfield pavement (`apps/tpt-civil-airfield/data/reference-nz.toml`)

13 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `light_asphalt_mm` | 80.0 | mm | placeholder thickness, light aircraft class, asphalt surfacing |
| `light_base_mm` | 200.0 | mm | placeholder thickness, light aircraft class, base course |
| `light_subbase_mm` | 250.0 | mm | placeholder thickness, light aircraft class, subbase |
| `medium_asphalt_mm` | 120.0 | mm | placeholder thickness, medium aircraft class, asphalt surfacing |
| `medium_base_mm` | 300.0 | mm | placeholder thickness, medium aircraft class, base course |
| `medium_subbase_mm` | 350.0 | mm | placeholder thickness, medium aircraft class, subbase |
| `heavy_asphalt_mm` | 150.0 | mm | placeholder thickness, heavy aircraft class, asphalt surfacing |
| `heavy_base_mm` | 350.0 | mm | placeholder thickness, heavy aircraft class, base course |
| `heavy_subbase_mm` | 450.0 | mm | placeholder thickness, heavy aircraft class, subbase |
| `ref_cbr_percent` | 5.0 | % | subgrade CBR at which the class thicknesses apply (placeholder) |
| `cbr_exponent` | 0.5 | - | placeholder exponent on the CBR ratio; not from a cited design method |
| `ref_annual_movements` | 5000.0 | movements/yr | annual aircraft movements at which the class thicknesses apply (placeholder) |
| `movement_exponent` | 0.1 | - | placeholder exponent on the traffic ratio; not from a cited design method |

### Bridge (`apps/tpt-civil-bridge/data/reference-nz.toml`)

47 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `slab_depth_ratio` | 25.0 | - | solid slab: depth about span/25, rule of thumb |
| `slab_concrete_factor` | 1.0 | - | solid slab: all depth is concrete |
| `slab_deck_slab_thickness_m` | 0.0 | m | the slab is the member |
| `slab_steel_kg_per_m2` | 0.0 | kg/m2 | no structural steel in concept |
| `slab_span_min_m` | 5.0 | m | applicability range |
| `slab_span_max_m` | 20.0 | m | applicability range |
| `beam_depth_ratio` | 18.0 | - | precast I-girder with composite deck, span/18 rule of thumb |
| `beam_concrete_factor` | 0.25 | - | girder concrete share of depth per m2 of deck at about 2.4 m girder spacing |
| `beam_deck_slab_thickness_m` | 0.2 | m | cast-in-place deck slab |
| `beam_steel_kg_per_m2` | 0.0 | kg/m2 | precast concrete girders; no structural steel in concept |
| `beam_span_min_m` | 15.0 | m | applicability range |
| `beam_span_max_m` | 45.0 | m | applicability range |
| `box_depth_ratio` | 20.0 | - | box girder, span/20 rule of thumb |
| `box_concrete_factor` | 0.35 | - | box webs and flanges share of depth per m2 of deck |
| `box_deck_slab_thickness_m` | 0.25 | m | box top slab |
| `box_steel_kg_per_m2` | 0.0 | kg/m2 | cast-in-place box; post-tensioning not quantified |
| `box_span_min_m` | 30.0 | m | applicability range |
| `box_span_max_m` | 120.0 | m | applicability range |
| `truss_depth_ratio` | 10.0 | - | steel truss, span/10 rule of thumb |
| `truss_concrete_factor` | 0.06 | - | deck slab and bracing share, concrete part only |
| `truss_deck_slab_thickness_m` | 0.2 | m | cast-in-place deck slab on steel floor beams |
| `truss_steel_kg_per_m2` | 400.0 | kg/m2 | steel truss and bracing per m2 of deck, indicative |
| `truss_span_min_m` | 40.0 | m | applicability range |
| `truss_span_max_m` | 200.0 | m | applicability range |
| `arch_depth_ratio` | 25.0 | - | deck depth above supports only; arch rib and ties not quantified |
| `arch_concrete_factor` | 0.0 | - | arch rib concrete not quantified in this release |
| `arch_deck_slab_thickness_m` | 0.2 | m | deck slab |
| `arch_steel_kg_per_m2` | 250.0 | kg/m2 | arch rib and hangers per m2 of deck, indicative |
| `arch_span_min_m` | 60.0 | m | applicability range |
| `arch_span_max_m` | 300.0 | m | applicability range |
| `cable_depth_ratio` | 80.0 | - | cable-stayed stiffening girder, span/80 rule of thumb; pylons not quantified |
| `cable_concrete_factor` | 0.3 | - | concrete share of stiffening girder |
| `cable_deck_slab_thickness_m` | 0.2 | m | deck slab |
| `cable_steel_kg_per_m2` | 300.0 | kg/m2 | steel girder and stays per m2 of deck, indicative |
| `cable_span_min_m` | 100.0 | m | applicability range |
| `cable_span_max_m` | 500.0 | m | applicability range |
| `column_per_pier` | 2.0 | - | two columns per pier |
| `pier_cap_depth_m` | 1.5 | m | pier cap depth |
| `pier_cap_width_m` | 2.0 | m | pier cap width along the bridge |
| `abutment_wall_thickness_m` | 0.6 | m | abutment wall thickness |
| `pile_diameter_m` | 0.9 | m | bored pile diameter |
| `pile_spacing_m` | 3.0 | m | pile spacing along the support line; two rows per support |
| `pile_rows_per_support` | 2.0 | - | two rows of piles per support |
| `pad_thickness_m` | 1.5 | m | spread footing thickness |
| `pad_margin_m` | 0.5 | m | footing margin beyond the cap |
| `bearing_spacing_m` | 2.5 | m | bearing spacing across the deck; at least two per support |
| `rebar_kg_per_m3_bridge` | 150.0 | kg/m3 | typical reinforced bridge concrete density, indicative |

### Dam, culvert and weir (`apps/tpt-civil-dam-culvert/data/reference-nz.toml`)

12 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `culvert_orifice_cd` | 0.6 | - | inlet-control orifice discharge coefficient, submerged inlet; check HDS-5 |
| `culvert_weir_cw` | 1.7 | - | inlet-control weir coefficient for a circular barrel, Q = Cw D H^1.5; check HDS-5 |
| `culvert_transition_hd` | 1.2 | - | headwater to diameter ratio where inlet control changes from weir to orifice flow |
| `culvert_entrance_ke` | 0.5 | - | entrance loss coefficient for outlet control (conservative typical value) |
| `culvert_manning_n` | 0.013 | - | Manning roughness for concrete barrel |
| `culvert_max_velocity_ms` | 6.0 | m/s | maximum barrel velocity before outlet protection is needed |
| `weir_francis_coeff` | 1.84 | m^0.5/s | sharp-crested weir, end contraction term 0.1 per end |
| `weir_end_contraction_coeff` | 0.1 | - | end contraction factor per contracted end (0.1 H per end) |
| `dam_upstream_slope` | 2.5 | H:V | upstream embankment slope, horizontal per vertical (placeholder) |
| `dam_downstream_slope` | 2.0 | H:V | downstream embankment slope, horizontal per vertical (placeholder) |
| `dam_crest_width_m` | 6.0 | m | embankment crest width (placeholder; set by the dam safety engineer) |
| `dam_freeboard_m` | 1.0 | m | freeboard above the design flood level (placeholder) |

### Drainage (`apps/tpt-civil-drainage/data/reference-nz.toml`)

11 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `idf_a` | 900.0 | mm.min^c/h | placeholder IDF coefficient; replace with site IDF data |
| `idf_b` | 8.0 | min | placeholder IDF coefficient |
| `idf_c` | 0.75 | - | placeholder IDF exponent |
| `design_duration_min` | 10.0 | min | design inlet time for all links (simplification; see drainage docs). Time of concentration is not iterated. |
| `pre_development_c` | 0.3 | - | rational runoff coefficient for the pre-development (rural) surface |
| `manning_n_concrete` | 0.013 | - | Manning roughness for concrete pipe, typical |
| `min_cover_m` | 0.9 | m | minimum cover over the crown; check against the council standard |
| `min_velocity_ms` | 0.75 | m/s | self-cleansing velocity, full-bore |
| `max_velocity_ms` | 6.0 | m/s | maximum velocity before scour protection is needed |
| `trench_width_allowance_m` | 0.6 | m | trench width added to the pipe diameter |
| `detention_duration_max_min` | 180.0 | min | longest storm duration tested for detention storage |

### Port (`apps/tpt-civil-port/data/reference-nz.toml`)

3 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `dredge_overdredge_m` | 0.5 | m | allowance dredged below design depth (overdredge) |
| `dredge_apron_margin_m` | 20.0 | m | dredged margin beyond the deck footprint on each side |
| `fender_spacing_m` | 12.0 | m | spacing of fender units along the berth face (placeholder) |

### Retaining wall (`apps/tpt-civil-retaining-wall/data/reference-nz.toml`)

12 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `soil_unit_weight_kn_m3` | 18.0 | kN/m3 | typical granular backfill, bulk density |
| `active_earth_coefficient_ka` | 0.3333333333333333 | - | Rankine active coefficient for level backfill, phi' about 30 deg (indicative) |
| `load_factor_earth` | 1.35 | - | ULS earth pressure factor, indicative; check against AS/NZS 1170 |
| `rebar_kg_per_m3` | 110.0 | kg/m3 | typical reinforced wall density (indicative) |
| `min_stem_thickness_m` | 0.2 | m | preliminary minimum stem thickness |
| `min_base_thickness_m` | 0.3 | m | preliminary minimum base thickness |
| `wall_thickness_ratio` | 0.1 | - | stem and base thickness = H/10, rule of thumb, not a code requirement |
| `cantilever_base_ratio` | 0.6 | - | cantilever base width = 0.6 H, rule of thumb, not a code requirement |
| `gravity_base_ratio` | 0.55 | - | gravity base width = 0.55 H, rule of thumb, not a code requirement |
| `gravity_top_width_m` | 0.3 | m | gravity wall top width |
| `excavation_width_allowance_m` | 0.5 | m | working space added to the base width |
| `excavation_depth_allowance_m` | 0.3 | m | over-excavation added to the wall height |

### Tunnel (`apps/tpt-civil-tunnel/data/reference-nz.toml`)

7 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `lining_min_m` | 0.25 | m | minimum final lining thickness |
| `lining_span_ratio` | 0.06 | - | lining thickness as a fraction of the internal span (width or diameter); placeholder rule |
| `excavation_overbreak_m` | 0.15 | m | radial overbreak beyond the outer lining line for bored excavation |
| `bored_min_cover_m` | 8.0 | m | cover from ground to crown at or above which the mixed option is bored; below it, cut-and-cover |
| `cut_cover_working_space_m` | 1.0 | m | working space each side of the outer lining in an open cut |
| `cut_cover_base_m` | 0.3 | m | base slab or blinding below the outer invert of a cut-and-cover box |
| `max_open_cut_depth_m` | 15.0 | m | open cut depth above which a warning is raised (support and dewatering cost rise sharply) |

### Water supply (`apps/tpt-civil-water-supply/data/reference-nz.toml`)

12 engineering values, none reviewed.

| Key | Value | Unit | What the file says |
|---|---|---|---|
| `peak_factor` | 2.0 | - | peak demand over average demand, applied to every node (placeholder) |
| `hazen_williams_c` | 120.0 | - | Hazen-Williams roughness for new pipe; a single value for all materials (simplification) |
| `max_velocity_ms` | 2.5 | m/s | maximum velocity at peak flow for pipe sizing (placeholder) |
| `max_gradient_m_per_km` | 10.0 | m/km | maximum headloss gradient at peak flow for pipe sizing (placeholder) |
| `min_pressure_m` | 20.0 | m | minimum pressure head at node (ground to HGL), placeholder |
| `max_pressure_m` | 75.0 | m | maximum pressure head at node before pressure management is needed, placeholder |
| `pump_efficiency` | 0.7 | - | wire-to-water pump efficiency, placeholder |
| `storage_days` | 1.0 | days | reservoir storage as days of average-day demand (placeholder) |
| `trench_width_allowance_m` | 0.6 | m | trench width added to the pipe diameter |
| `fire_flow_lps` | 25.0 | L/s | placeholder fire flow at one node; set by the water authority's standard |
| `min_fire_residual_m` | 10.0 | m | placeholder minimum residual pressure during fire flow; set by the water authority |
| `per_capita_lpd` | 250.0 | L/person/day | placeholder average use per person; set from local consumption data |
