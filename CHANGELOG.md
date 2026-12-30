# Changelog

## [0.7.0] - 2026-12-30

An area says in which year work has to begin and which figures are missing. No verdict of 0.6.0 changes.

### Added

- `[lead_time]`: months for a cable, a transformer and turned connections, with source and date. Every measure then has
  the month by which its work has to begin, and the area sums streets and costs by that year.
- One list of the figures that are missing, with the streets that lack them and the study where one entry serves them
  all. It includes what an unpriced fix lacks that might be the cheapest.
- The answer says until when a street holds at 5, 10 or 20 % accepted futures.
- The desk selects streets by the start of work and by a missing figure, and says while you decide by when work would
  have to begin. The interface and the assistant's tools take `start` and `missing`.
- `area.csv` has the columns `start by` and `missing`. They stand between others: read the columns by name.

### API

- `Fixed.missing` is a `Missing` with the entry it belongs to, and is there without `[prices]` too.
- New: `LeadTimes`, `Study.lead_time`, `Fixed.months`, `Laid.months`, `Outcome.shares`, `Verdict::at`, `Plan.start`,
  `AreaStreet.missing`, `Area.starts` and `.missing`.

## [0.6.0] - 2026-12-30

Connection requests are held to the risk the street itself may take and answered with the fix that makes them fit.
Phases are turned once instead of every year. The demonstration keeps every verdict of 0.5.1.

### Changed results

- A connection request fits if the street with it breaks a limit in no more of the first 500 futures than the study
  accepts. A single new broken future no longer refuses it, and a street that already breaks takes no more load.
- `balance_phases` turns connections once, in the first year that breaks, and as few as it takes.
- The range beside a count holds at 95 % over all four looks and leaves out the accepted share exactly where the
  verdict is settled.
- "In 9 of 10 futures" is rounded to the nearest tenth, and says 10 of 10 only if all break.
- Second cables are counted in whole metres, so costs can be checked by hand.
- gridflow 0.23 reads the star-point earthing of transformers from pandapower's file; an imported grid may answer
  differently.

### Added

- `[peak_shaving]`: solar systems count with at most this share of their module power (§ 11 (2) EnWG).
- A `[[request]]` without `kw` asks how much fits. Requests name the fixes with which they fit, from when and at what
  cost, and count a decided fix, so a decision calculates a street with requests again.
- The highest ten minutes of households, heat pumps and cars with their simultaneity, and the fixed loads in kW.
- `area.csv` has the share of broken futures for every year.
- The desk asks and takes back connection requests, shows how long a limit breaks and what looks odd in a grid, names
  the street to decide next, and finds decisions that are not enough (`short=true`).

### Fixed

- A decision or study somebody else saved a moment ago is not overwritten, and typed text outlives a file that is gone
  for a moment.
- A saved study keeps its permissions and link and is on the disk before the service says so. An event that could not
  be written is written at the next look.
- A calculation that breaks off refuses its street instead of ending all work.
- Sums in *Was muss gebaut werden?* name the transformers and metres whose cost is unknown.
- *Was wäre, wenn* compares shares, and *Die schlechteste* explains the limit the answer names.
- Stated shares keep a decimal: 7.5 % is not shown as 8 %.

### Faster

- Futures are shared out over all cores: about four times faster on many cores.

### API

- `Offer`: `already` is gone; new are `broken`, `settled`, `until`, `counted`, `ways` and `said`.
- New: `Outcome.peaks` and `.fixed`, `Verdict.said`, `Lasting.said`, `Fixed.rules`, `Plan.idle`, `peak_shaving`.
- `Street::with_cables` is `Street::with_fix` and takes `Rules`. `verdict::range` takes the error of each side.
- `Journal::each` replaces `Journal::all`; `files::save` stands beside `files::write`.

## [0.5.1] - 2026-12-22

### Changed

- gridflow 0.21. Its CGMES reader is now opt-in, so gridplan's builds and the report's module no longer carry
  it. No result changes.

## [0.5.0] - 2026-12-22

Phases turned before anything is built, connection requests answered, and the desk on the stack's design.

### Study

- `balance_phases = true`: a fix that turns three-phase house connections onto other phases, feeder by feeder,
  keeping the phase sequence. It assumes the operator knows every home's devices. Taken over with `like`.
- `prices.phase_turn`: euros per turned connection. Without it the cost is unknown and the answer names the rate.
- `[[request]]`: up to eight connection requests (load or solar, kW, node, year). Each is judged against the same
  futures without it: it fits if it breaks no limit that a future holds without it; otherwise the answer gives
  the most that fits and the hours a flexible connection under § 17 (2b) EnWG would limit. Requests change no
  verdict and are not taken over with `like`.
- A request year that is not examined is refused with the years that are.

### Report, area and desk

- A section "Anschlussanfragen" in the report and on the desk street page; the command line prints the answers.
- A fix names and prices the connections it turns; periods count them, and the street table has
  `connections turned`.
- Periods count measures that do not reach the last year (`short`), shown under "Fehlt darin".
- The report stops and says so at the first calculation error.
- The desk: drawn from the Open Utility Stack's tokens, type ramp and icons on Tailwind CSS 4, with a gallery at
  `/?gallery`, a design lint in the build and accessibility checks in light, dark and more contrast. An unknown
  street says so and appears once its study is put in, an unknown path shows a not-found page, and closing the decision form returns
  the focus to its button.

### API

- `balance_phases` in `Fix`, `turned` in `Work` and `Period`, `short` in `Period`, `phase_turn` in `Prices`.
- `request` in `Study`, `offers` in `Outcome`, the schema `Offer`.

### Changed

- gridflow 0.20 without its CGMES reader, cloudevents-kit 0.3, serde_json 1.0.157. Answers are unchanged.
- `CLA.md`, a pull request template and `CONTRIBUTING.md`.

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
