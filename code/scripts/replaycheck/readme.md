# replaycheck

Run solution recordings against a local levelset from the ChipDX repository root.
Pass a levelset directory or its `index.json` to check the `replays` array in
each level. This works with direct levels and relative level references.

```sh
cargo run -p replaycheck -- levelsets/lily-marshes
```

The check fails if the set is empty, a level has no embedded recordings, or any
recording fails to reach `GameOver(LevelComplete)`. The Lily Marshes test in
`cargo test -p chipcore` also checks ticks, steps and bonks.

## External recordings

Pass a second argument to check a directory of separate replay files instead.
For example, to install Pocket Wonders for local play and testing, clone it once
into the ignored directory below.

```sh
git clone https://github.com/CasualX/pocket-wonders.git levelsets/pocket-wonders
```

Update it independently with `git -C levelsets/pocket-wonders pull --ff-only`.
To test the current checkout, run

```sh
cargo run -p replaycheck -- levelsets/pocket-wonders levelsets/pocket-wonders/replays
```

External replay files are matched by their `level_name` field independently of
filenames. Matching is exact and level names must be unique.

Missing names or levels warn and skip. A matched replay passes only when the game
emits `GameOver(LevelComplete)`. The tool ignores recorded ticks, steps and bonks.
Failures, invalid files and loading errors return a nonzero exit status. The
summary lists passed, failed and skipped recordings and warns if none were checked.
These recordings are not automatically run by `cargo test`.
