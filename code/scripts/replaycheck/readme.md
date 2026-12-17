# replaycheck

Run solution recordings against a local levelset.
Pass a levelset directory or its `index.json` to check the `replays` in each level.
This works with direct levels and relative level references.

## Embedded recordings

```sh
cargo run -p replaycheck -- $LEVELSET
```

The check fails if the set is empty, a level has no embedded recordings, or any
recording fails to reach `GameOver(LevelComplete)`.

## External recordings

Pass a second argument to check a directory of separate replay files instead.

```sh
cargo run -p replaycheck -- $LEVELSET $REPLAYS
```

External replay files are matched by their `level_name` field independently of
filenames. Matching is exact and level names must be unique.

Missing names or levels warn and skip. A matched replay passes only when the game
emits `GameOver(LevelComplete)`. The tool ignores recorded ticks, steps and bonks.
Failures, invalid files and loading errors return a nonzero exit status. The
summary lists passed, failed and skipped recordings and warns if none were checked.
These recordings are not automatically run by `cargo test`.
