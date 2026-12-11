# gridplan-service

What a service beside [gridplan](https://github.com/hupe1980/gridplan) needs. `gridpland` is built on it, and
a service of your own behaves the same way: on this machine only unless decided otherwise, known hosts and an
optional token, probes and metrics on their own address, events in a file that a reader follows with a cursor,
refusals after RFC 9457, and a clean stop.

```console
$ cargo add gridplan-service --features mcp
```

The example `own_service` in the repository is a whole service in under 100 lines:

```console
$ cargo run -p gridplan-service --example own_service
```

The feature `mcp` adds tools for agents over HTTP. The crate
knows nothing of streets: the calculation is `gridplan-core`, the events are in `gridplan-events`.

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
