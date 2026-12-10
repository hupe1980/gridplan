# AGENTS.md — gridplan

Planning for low-voltage distribution grids: what a street needs as heat pumps, electric
cars and solar arrive, and what it costs. `README.md` describes the repository; this file
holds the standing rules for an agent.

## Ground rules

- **The repository is private.** Nothing from it is published until the maintainer says so.
- **Breaking changes are fine:** hard cuts, a note in `CHANGELOG.md`.
- **Some working directories are gitignored** (`concepts/`, `specs/`, `.specify/`,
  `.claude/`, feedback files). Nothing committed may point into them.
- **Docs and comments state current truth only.** History goes in `CHANGELOG.md`.
- **Cite the norm or the paper** in doc comments, never an internal decision id.

## Invariants

- `unsafe_code` forbidden, MSRV 1.88; a new crate sets `publish = false` until it is meant
  for crates.io.
- Grid calculation belongs to the `gridflow` crate; never reimplement it here.
- Planning only: nothing here switches or limits a device.
- Every random draw comes from a stated seed; the same input and seed give the same result.
- A result states its assumptions. "Unknown" is a valid result; a silent default is not.
- No operator's real grid, customer or meter data in the repository, tests or fixtures.

## Build and test

```bash
just ci     # test, lint, deny: the gate
```
