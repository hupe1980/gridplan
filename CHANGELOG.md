# Changelog

## [Unreleased]

## [0.4.0] - 2026-12-14

New solar systems by Q(U), the factory setting of VDE-AR-N 4105:2026, in the power flow.

### Study

- `[reactive]` takes `curve`, `q_u` or `cos_phi_p`; it is required. Q(U), the characteristic new inverters
  leave the factory with under VDE-AR-N 4105:2026-03, follows the voltage at the connection in the power flow:
  each connection's new systems as one inverter of their summed rated power, on only while they make power.

### Report and desk

- The report lets you choose the characteristic beside its cos φ; the lines to paste carry `curve`.

### API

- `curve` in both `reactive` schemas.

### Changed

- gridflow 0.18. A study reads only the voltages and loadings it judges, not every phasor and
  flow: on the demo street a third faster with a third of the memory, same answer.
- `ci.log` and `ci.code` are no longer in the repository.

## [0.3.0] - 2026-12-14

How long a limit breaks, how sure that is, and the study sections a planner needs to state their grid.

### Study

- `[medium_voltage]`: the voltage of medium voltage on the cold days and the clear day.
- `[loading]`: the loading allowed for ten minutes, such as 1.2 for a transformer's cyclic loading.
- `[feed_in]`: a cap on what new solar systems feed in at their connection; `years` ends it, as § 9 EEG 2027
  does below 20 kW at the smart meter's control test.
- `[reactive]`: new solar systems draw reactive power by the cos φ(P) characteristic of VDE-AR-N 4105.
- `[tariff]`: a share of cars waits for a cheap window and starts when it opens.
- `[earthing]`: the street is built four-wire (TN-C-S) and voltages are judged against the neutral;
  `transformer_ohm` and `earth_ohm_m` are optional.
- All are part of the question, taken over with `like`, named in the answer; the report has a slider for the
  feed-in cap, cos φ and the tariff. Without them, the answer names the default as gridplan's own assumption.
- A study that cannot be read names its file, line and field, in English and German.

### Answer

- How long: for the first year that breaks, up to 20 broken futures are calculated at every 10-minute step:
  the longest stretch, and how many pass EN 50160's weekly test, with a 95 % Clopper-Pearson range for all
  broken futures. `gridplan future` shows it for one future.
- Where no fix lasts to the last year, the fix that holds longest is named with its year.
- Elements are named as the export names them (pandapower's `name`, SimBench's `id`).

### Report and desk

- The report keeps the old answer in place while it calculates, has a bar of its sections, rings the worst
  place, and links back to its area.
- The desk has a bar with four places: *Überblick*, *Straßen*, *Zu klären* and *Annahmen*. It marks refused
  fields and asks before unsaved changes are lost.
- The documentation exists in English and German.

### API

- New: `measure`, `lasting`, `Measured`, `Lasting`, `Spell`, `Outcome::{lasting, longest, names}`,
  `Street::{four_wire, names}`, `Assumed::{medium_voltage, loading, feed_in, reactive, tariff, four_wire}`.
  The module's `cheapest` request returns `{cheapest, longest}`; `text::future` takes the names.
- `openapi.json` types every assumption.
- gridflow 0.15.

### Fixed

- `gridplan check` read a neutral's own row as a phase when it judged the voltage without load.
- The source and date of `[cable]` reached the terminal without control characters removed.

## [0.2.0] - 2026-12-12

Grids as they are exported, and the same result to the last bit everywhere.

- A grid is the JSON `pandapower.to_json` writes, a folder of SimBench's CSV tables or gridflow's JSON, in
  `gridplan new`, a study's `grid`, `gridplan area` and `gridpland`. No Python step. `gridplan check` names
  the format. What an export holds that cannot be represented is refused by table, row and field, in English
  and German; a changed table is a changed grid.
- What an import fills in where an export leaves a value open is named with every answer, one hint for each
  kind: a vector group (Dyn5), the short-circuit power upstream, zero-sequence values.
- Results are the same to the last bit on every processor and in the browser. A test pins the
  demonstration's findings; clippy refuses the platform's elementary functions.
- gridflow 0.13; the unmaintained `paste` is gone.
- `gridplan_core::import` reads exports. Changed: `gridplan::files::grid` returns a `GridFile`, and
  `files::open` also returns the format.
- `gridplan check` counts "1 transformer".
- `just grids` answers the six SimBench grids from both exports.

## [0.1.1] - 2026-12-12

- Install with `brew install hupe1980/tap/gridplan` or `cargo install gridplan --locked`; each release carries binaries
  for macOS on Apple silicon and Linux.
- `gridplan-events` and `gridplan-service` are on crates.io; a tag publishes every crate in `crates/`.
- Crates link the repository, the documentation site and, for `gridplan-core`, docs.rs.
- The documentation site is published to GitHub Pages by `pages.yml`.
- Help and doc comments corrected where they no longer matched the code.

## [0.1.0] - 2026-12-11

The first version that answers.

- **One street:** `demo`, `new`, `check`, `run`, `report` and `future`. The answer is the year until which the street
  holds, what breaks first, where and when, drawn until the verdict is settled or said to be close.
- **Fixes on the same futures:** second cable, larger or regulated transformer, and § 14a EnWG control as a bridge;
  each with its cost, and the cheapest that lasts. `second_cable` and `transformer_steps` are rules that fit any street.
- **The report:** one offline HTML file that calculates again in the browser; `--result-only` leaves the grid out.
- **Your own grid:** solar systems, known devices, blocks of flats, fixed loads and the neutral can be stated;
  implausible figures are named with every answer.
- **Homes as measured:** household and heat pump peaks fitted to the 34 houses of WPuQ.
- **Many streets:** `like`, `gridplan new --like` and `gridplan area`: the order in which streets break, and what has to
  be built by period, at your `[prices]`. Answers are kept and calculated again only when their inputs change.
- **Decisions:** `[decision]` records fix, year, reason, who and when.
- **The service `gridpland`:** desk, REST, CloudEvents, read-only MCP tools, probes and metrics; search, filters and
  decisions for many streets at once.
- **Languages:** German in the report, area and desk; English on the command line; both in JSON.
- **Crates:** `gridplan-core` (the calculation, also for WebAssembly), `gridplan-events` and `gridplan-service`; only
  `gridplan` and `gridplan-core` are on crates.io. Power flows by gridflow 0.10.

## [0.0.1] - 2026-12-10

The workspace, its CI and the release workflow. Reserves the crate name; no code yet.
