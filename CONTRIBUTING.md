# Contributing to gridplan

By opening a pull request, you license your contribution under the [Platform Contributor License Agreement](CLA.md).

## Before you open a pull request

```sh
just doctor   # the tools the recipes need
just ci       # the gate: tests on stable and 1.88, lint, purity, cargo deny, module parity, report, desk, site
```

Nothing is merged until `just ci` passes. After a change to `gridplan-core` run `just wasm`, after a change to
`web/desk` or `openapi.json` run `just desk`, and after a visible change to a page run `just shots`; commit what
they build with the change. [AGENTS.md](AGENTS.md) holds the rules every change follows: grid calculation stays in
`gridflow`, every random draw comes from a stated seed, a result states its assumptions, and no operator's real
grid, customer or meter data enters the repository. Cite the norm or the paper in doc comments. State every
breaking change in [CHANGELOG.md](CHANGELOG.md).

Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md), never in an issue.
