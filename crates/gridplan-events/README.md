# gridplan-events

The events of [gridplan](https://github.com/hupe1980/gridplan), for whoever reads them. Planning software
answers until which year a street's low-voltage grid holds; these events say that an answer changed.

| Type | When | Data |
|---|---|---|
| `de.gridplan.street.answered` | A street has its first answer, or another one than before | Until when it holds, the counts by year, what breaks first, the cheapest lasting fix, and the one that was decided |
| `de.gridplan.street.withdrawn` | The last answer no longer stands | Whether the study is refused or removed |

```console
$ cargo add gridplan-events --features serde
```

```rust
let event = gridplan_events::find("de.gridplan.street.answered").unwrap();
assert_eq!(event.classification, gridplan_events::Classification::Internal);
```

Without features the crate has no dependencies and no `std`. `serde` adds the payload types, `envelope` builds
and opens CloudEvents and refuses what is incomplete. No event holds a grid or names a person.

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
