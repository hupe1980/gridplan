# gridpland

The reference service of [gridplan](../../README.md). It watches a folder of studies, answers a street as soon as
its files change, and shows all of them in the browser.

<a href="../../site/static/shots/desk-light.webp"><picture><source media="(prefers-color-scheme: dark)" srcset="../../site/static/shots/desk-dark.webp"><img src="../../site/static/shots/desk-light.webp" alt="How many of twelve streets hold in which year, and what has to be built by period"></picture></a>

```console
$ cargo install --path services/gridpland --locked
$ gridplan demo && gridpland musterstrasse
The desk is at http://127.0.0.1:8090
```

| It offers | Where |
|---|---|
| The desk, in German | `/` |
| REST, described in [openapi.json](openapi.json) | `/api/v1` |
| Events when an answer changes | `/api/v1/events` |
| Two reading tools for assistants (MCP) | `/mcp` |
| Probes and metrics, on an address of their own | `--ops 127.0.0.1:9464` |

The folder holds everything; there is no database. The service calls nobody, and only this machine reaches it
until you give it a token and an address. [The documentation](../../site/content/docs/service.md) explains how.

The desk is built from [web/desk](../../web/desk) and its build is compiled in, so running the service needs no
Node. For a service of your own, start from
[`gridplan-service`](../../crates/gridplan-service).
