# AGENTS.md — gridplan

Planning for low-voltage distribution grids: what a street needs as heat pumps, electric
cars and solar arrive, and what it costs. `README.md` describes the repository; this file
holds the standing rules for an agent.

## Ground rules

- **Releases come from a version tag** (`release.yml`: crates.io, binaries, Homebrew), the site from
  `main` (`pages.yml`). Nothing else is published.
- **Breaking changes are fine:** hard cuts, a note in `CHANGELOG.md`.
- **Some working directories are gitignored** (`concepts/`, `specs/`, `.specify/`,
  `.claude/`, feedback files). Nothing committed may point into them.
- **Docs and comments state current truth only.** History goes in `CHANGELOG.md`.
- **Cite the norm or the paper** in doc comments, never an internal decision id.

## Invariants

- `unsafe_code` forbidden, MSRV 1.88. Every crate in `crates/` is on crates.io; `services/` and `tools/`
  set `publish = false`.
- Grid calculation belongs to the `gridflow` crate; never reimplement it here.
- Planning only: nothing here switches or limits a device.
- Every random draw comes from a stated seed; the same input and seed give the same result.
- A result states its assumptions. "Unknown" is a valid result; a silent default is not.
- No operator's real grid, customer or meter data in the repository, tests or fixtures.

## Layout

| Folder | Rule |
|---|---|
| `crates/gridplan-core` | Pure: no file, clock, environment or network |
| `crates/gridplan` | The command line. `report/` is the page: plain HTML, CSS and JavaScript, German, no build step, because a report is one offline file |
| `crates/gridplan-events` | Event types, payloads and schemas. `no_std` without features |
| `crates/gridplan-service` | What any service needs; knows no street |
| `services/gridpland` | The reference service. Its interface is `openapi.json`; it calls nobody |
| `tools/gridplan-wasm` | Its build is committed as `crates/gridplan/report/gridplan.wasm` |
| `tools/checks` | Comparisons with public data: `just homes`, `just grids` |
| `web/desk` | The desk of `gridpland`: React and TypeScript, German. `dist/` is committed and compiled in |
| `web/report` | Browser tests of report and site, and the script that takes the screenshots |
| `packaging/homebrew` | The formula a release writes into `hupe1980/homebrew-tap` |
| `site` | The documentation (Zola), English, no script |

A text a planner reads exists in English for the command line and in German for the report.
Text from a study or grid reaches the page through `textContent` only.

## Build and test

```bash
just ci     # tests, lint, module, browser, site: the gate
just wasm   # after a change to gridplan-core: rebuild the committed module
just desk   # after a change to web/desk or openapi.json: rebuild the committed desk
just shots  # after a visible change to a page: take the screenshots again
just serve  # the documentation on this machine, rebuilt on every change
```
