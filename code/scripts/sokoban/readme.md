# Sokoban generator

This script uses brute force to generate the hardest Sokoban from the given level.

Isolate your puzzle in a dedicated level json. Every empty `Floor` tile is a possible starting square for a new dirt block. Use `Gravel` for space that should start empty but still allow pushes during play. Existing blocks and items keep their starting positions.

## Examples

Try every placement of five new blocks.

```sh
cargo run --release -p sokoban -- level.json --blocks 5 --all -o five.json
```

For a sampled search, use a seed and optionally refine the best layout.
Refinement tries moving one generated block to each free floor square and repeats while the score improves.

```sh
cargo run --release -p sokoban -- level.json --blocks 5 --samples 20000 --seed 2 --refine -o sampled.json
```

Solve an existing puzzle with no new blocks.

```sh
cargo run --release -p sokoban -- level.json --blocks 0 -o solved.json
```

The generator replaces previous replays with the verified solution and clears old trophies.
It writes JSON to stdout if you omit `-o`.

## How scoring works

The generator maximizes **the shortest solution in directional actions** in the simplified simulator. A walk, push or flick costs one action. Unavoidable sliding and teleport movement are included in the action that triggers them. A choice to override a force floor starts a new action.

Breadth-first search tries four directions at each player position. It stores each distinct board and inventory once, with a bitmap of visited player positions. Walking shares the tile array until an interaction changes it. Only exhausted searches can contribute dead ends to other placements in the same batch.

When a candidate can beat the current best, the generator plays its solution in `chipcore`. If validation fails, the search keeps the previous winner and continues. The embedded replay proves the level can be completed. Timing-dependent shortcuts can make a level easier in the full game.

## Restrictions

The generator checks the template before searching. It rejects terrain and entities outside the tables below.

- Set the map width and height to 3-255 tiles each. Small puzzles are much cheaper to search.
- Include exactly one `Player` and at least one `Exit` tile.
- Set `required_chips` to an integer from 0 to 65,535.
- Time limit and camera triggers are ignored.
- Keep all entities and connection endpoints inside the map.
- Each connection must run from `BrownButton` to `BearTrap`.

### Terrain types

| How the simulator treats the tile | Allowed terrain names in JSON |
|---|---|
| Floor | `Floor`, `Blank`, `Hint`, `FakeExit`, `BlueButton` |
| Ground and hazards | `Gravel`, `Dirt`, `Water`, `LilyPad`, `Fire` |
| Floor with a dirt block | `DirtBlock` |
| Solid wall | `Wall`, `CloneMachine`, `InvisibleWall`, `HiddenWall`, `RealBlueWall`, `WaterHazard`, `Socket` |
| Special walls | `FakeBlueWall`, `RecessedWall` |
| Thin walls | `ThinWallN`, `ThinWallE`, `ThinWallS`, `ThinWallW`, `ThinWallNE`, `ThinWallNW`, `ThinWallSE`, `ThinWallSW`, `ThinWallH`, `ThinWallV` |
| Locks | `RedLock`, `BlueLock`, `GreenLock`, `YellowLock` |
| Toggles | `GreenButton`, `ToggleWall`, `ToggleFloor` |
| Traps | `BrownButton`, `BearTrap` |
| Other | `Exit`, `Teleport` |
| Ice | `Ice`, `IceNE`, `IceNW`, `IceSE`, `IceSW` |
| Force floors | `ForceN`, `ForceE`, `ForceS`, `ForceW` |

### Entity types

| Role | Allowed entity kinds in JSON |
|---|---|
| Player | `Player` |
| Blocks | `Block`, `IceBlock` |
| Chips and sockets | `Chip`, `Socket` |
| Keys | `RedKey`, `BlueKey`, `GreenKey`, `YellowKey` |
| Boots | `Flippers`, `FireBoots`, `IceSkates`, `SuctionBoots` |
| Hazards | `Thief`, `Bomb` |

Use the `Socket` entity for a gate that opens once the player has collected enough chips. The simulator treats `Socket` terrain as a solid wall. Colored locks are terrain and their keys are entities.

### Starting positions

- The player must start alone. Each other tile can hold at most one block and one other entity. For example, a block can cover a key. A `DirtBlock` tile already contains a block.
- Only blocks can start inside tiles listed as solid walls. A `CloneMachine` must always be empty.
- Only `Player`, `Socket` and `Thief` can start on force floors.
- Omit `face_dir` for blocks starting on ice (including corners), a `BearTrap` or a `Teleport`.
- The generator adds blocks only to unoccupied `Floor` tiles. Other terrain that behaves like floor stays free of new blocks.

### Simulation limits

The simulator resolves moving blocks before continuing Chip's automatic movement. It approximates simultaneous movement, trap momentum and blocked slides. It does not search arbitrary waits or mid-slide interceptions. To avoid endless loops, it limits automatic player moves and block slides separately to four times the number of map tiles per action.

## Search controls

- Without `--blocks`, the generator adds at least one block. On compact static bridge puzzles it estimates the minimum number needed for water. The optional bridge pruning uses a 64-square mask after trimming walls. Larger and more complex boards skip this optimization.
- `--all` enumerates every placement for the chosen block count. `--samples N` samples up to N placements. The default is 1,000 or all placements for bridge puzzles with at most 150,000 combinations. The default seed is 1.
- `--max-states` defaults to 1,000,000 visited positions per placement. The generator reports cutoffs separately from exhausted searches. Increase the limit to retry expensive layouts. Set `RAYON_NUM_THREADS` to reduce parallelism and memory use on large boards.
- Only a full search without cutoffs or rejected contenders establishes the best score for that block count within the simplified rules.

After transplanting a puzzle, check whether new entrances, equipment or approaches to blocks change the solution.
