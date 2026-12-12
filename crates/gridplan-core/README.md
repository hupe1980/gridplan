# gridplan-core

The calculation behind `gridplan`: futures of a low-voltage street with heat pumps, electric cars
and solar, judged by full unbalanced power flows ([gridflow](https://crates.io/crates/gridflow)).

```console
$ cargo add gridplan-core
```

```rust
use gridplan_core::{RunOptions, Street, Study, demo, run, text};

let study = Study::from_toml(demo::STUDY).unwrap();
let street = Street::new(demo::STREET, &study).unwrap();
let outcome = run(&street, &study, &RunOptions::default()).unwrap();
assert_eq!(outcome.verdict.until, Some(2030));
println!("{}", text::answer(&outcome));
```

- The same study gives the same findings, to the last bit, on every platform, in WebAssembly and with any number
  of threads.
- The crate opens no file, reads no clock and builds for WebAssembly.
- `import::grid` and `import::simbench` turn pandapower's file and SimBench's tables into the grid `Street::new`
  reads, with a hint for each value they filled in, or name each row they cannot represent.
- `Study::from_toml_like` reads a study that follows another one; `area` puts many answers in order.
- An `Outcome` carries the study, every assumption with its source and every future.

The [API](https://docs.rs/gridplan-core) lists every type; the [documentation](https://hupe1980.github.io/gridplan/docs/)
explains the study file, the model and how it was checked.

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
