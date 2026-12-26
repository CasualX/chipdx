use serde_json::json;

use super::*;

fn template(rows: &[&str]) -> chipty::LevelDto {
	let mut data = Vec::new();
	let mut entities = Vec::new();
	let mut legend = Vec::new();
	for (y, row) in rows.iter().enumerate() {
		assert_eq!(row.len(), rows[0].len());
		for (x, ch) in row.chars().enumerate() {
			let kind = match ch {
				'P' => Some("Player"),
				'B' | '<' => Some("Block"),
				'I' => Some("IceBlock"),
				'k' => Some("RedKey"),
				'g' => Some("GreenKey"),
				'c' => Some("Chip"),
				's' => Some("Socket"),
				'b' => Some("Bomb"),
				'f' => Some("Flippers"),
				't' => Some("Thief"),
				_ => None,
			};
			if let Some(kind) = kind {
				entities.push(json!({"kind":kind, "pos":[x,y]}));
			}
			let tile = match ch {
				'#' => chipty::Terrain::Wall,
				'~' => chipty::Terrain::Water,
				'E' => chipty::Terrain::Exit,
				'<' => chipty::Terrain::ThinWallW,
				'k' => chipty::Terrain::Gravel,
				'D' => chipty::Terrain::RedLock,
				'G' => chipty::Terrain::GreenLock,
				'>' => chipty::Terrain::ThinWallE,
				'i' => chipty::Terrain::Ice,
				'r' => chipty::Terrain::ForceE,
				'l' => chipty::Terrain::ForceW,
				'F' => chipty::Terrain::Fire,
				'T' => chipty::Terrain::Teleport,
				'R' => chipty::Terrain::RecessedWall,
				'L' => chipty::Terrain::LilyPad,
				'+' => chipty::Terrain::GreenButton,
				'|' => chipty::Terrain::ToggleWall,
				'd' => chipty::Terrain::Dirt,
				'.' => chipty::Terrain::Floor,
				_ if kind.is_some() => chipty::Terrain::Floor,
				_ => panic!("Unknown tile {ch}"),
			};
			if !legend.contains(&tile) {
				legend.push(tile);
			}
			data.push(legend.iter().position(|&t| t == tile).unwrap());
		}
	}
	serde_json::from_value(json!({
		"name": "Test",
		"required_chips": 0,
		"entities": entities,
		"map":{
			"width": rows[0].len(),
			"height": rows.len(),
			"data": data,
			"legend": legend,
		},
	})).unwrap()
}

fn corridor(row: &str) -> chipty::LevelDto {
	let wall = "#".repeat(row.len());
	template(&[&wall, row, &wall])
}

fn solve(mut level: chipty::LevelDto, blocks: &[Pos]) -> (usize, chipty::ReplayDto) {
	let board = Board::parse(&level).unwrap();
	let Outcome::Solved(path) = Search::default().solve(&board, blocks, 100000) else {
		panic!("Expected solution for {:?}", level.name)
	};
	board.place(&mut level, blocks);
	let replay = replay::verify(&level, &board, blocks, &path).expect("engine disagrees");
	let game = chipcore::GameState::replay(&level, 0, &chipty::decode(&replay.inputs));
	assert_eq!(game.game_over_reason(), Some(chipcore::GameOverReason::LevelComplete));
	(path.len(), replay)
}

#[test]
fn three_layers_survive_pushing_over_a_key_on_gravel() {
	assert_eq!(mem::size_of::<Tile>(), 3);
	let level = corridor("#PBk~DE#");
	let board = Board::parse(&level).unwrap();
	let mut s = board.initial.clone();
	let key = 8 + 3;
	s.step(&board.map, Dir::E).unwrap();
	assert_eq!(s.tiles[key], Tile { terrain: Terrain::Gravel, object: Object::RedKey, block: Block::Dirt });
	assert_eq!(s.keys[0], 0);
	s.step(&board.map, Dir::E).unwrap();
	assert_eq!(s.tiles[key], Tile { terrain: Terrain::Gravel, ..Tile::default() });
	assert_eq!(s.tiles[key+1].terrain, Terrain::Dirt);
	assert_eq!(s.keys[0], 1);
	assert_eq!(board.initial.tiles[key].block, Block::None);
	assert_eq!(solve(level, &[]).0, 5);
}

#[test]
fn layered_start_and_multiple_locks() {
	let mut level = corridor("#Pk~DE#");
	level.entities.push(serde_json::from_value(json!({"kind":"Block","pos":[2,1]})).unwrap());
	assert_eq!(solve(level, &[]).0, 4);
	assert_eq!(solve(corridor("#PkkDDgGGE#"), &[]).0, 8);
}

#[test]
fn collects_key_opens_door_and_builds_bridge() {
	let level = corridor("#PkD..~E#");
	let board = Board::parse(&level).unwrap();
	assert_eq!(board.bridge.as_ref().unwrap().min_fills, 1);
	assert_eq!(board.floor, [13, 14]);
	assert!(matches!(Search::default().solve(&board, &[], 1000), Outcome::Impossible));
	assert_eq!(solve(level, &[13]).1.steps, 6);
}

#[test]
fn flick_through_block_side_panel_only() {
	let level = template(&["######", "#P<~E#", "#..###", "######"]);
	let (actions, replay) = solve(level, &[]);
	assert_eq!(replay.bonks, 1);
	assert_eq!(actions, replay.steps as usize + 1);
	let board = Board::parse(&corridor("#P>B~E#")).unwrap();
	assert!(matches!(Search::default().solve(&board, &[], 1000), Outcome::Impossible));
}

#[test]
fn cutoff_does_not_cache_a_false_dead_end() {
	let board = Board::parse(&corridor("#PB.~E#")).unwrap();
	let mut search = Search::default();
	assert!(matches!(search.solve(&board, &[], 1), Outcome::Cutoff));
	for _ in 0..2 {
		assert!(matches!(search.solve(&board, &[], 10), Outcome::Solved(path) if path.len() == 4));
	}
}

#[test]
fn rejects_unsupported_tiles_and_entities() {
	let mut level = corridor("#P.E#");
	level.map.legend[1] = chipty::Terrain::ForceRandom;
	assert!(Board::parse(&level).err().unwrap().contains("ForceRandom"));
	level.map.legend[1] = chipty::Terrain::Floor;
	level.entities[0].kind = chipty::EntityKind::Teeth;
	assert!(Board::parse(&level).err().unwrap().contains("Teeth"));
}

#[test]
fn enumerates_each_placement_once_and_samples_reproducibly() {
	let floor = [1, 5, 6, 9, 100];
	let n = search::choose(5, 2).unwrap();
	assert_eq!(n, 10);
	let placements: HashSet<_> = (0..n).map(|i| search::placement(&floor, 2, i)).collect();
	assert_eq!(placements.len(), 10);
	assert!(placements.iter().all(|p| p[0] < p[1] && p.iter().all(|pos| floor.contains(pos))));
	let sample = search::sample(n, 9, 123);
	assert_eq!(sample, search::sample(n, 9, 123));
	assert_eq!(sample.iter().collect::<HashSet<_>>().len(), 9);
	assert!(search::choose(100, 50).is_none());
}

#[test]
fn ranks_by_shortest_action_count() {
	let level = template(&["#######", "#P...E#", "#.....#", "#######"]);
	let options = Options { placements: Placements::All, ..Options::default() };
	let winner = generate(&level, &options).unwrap();
	// All three tiles on the direct path tie, so the last tile wins.
	assert_eq!(winner.placement, [11]);
	assert_eq!(winner.actions, 6);
	let replay = &winner.level.replays.as_ref().unwrap()[0];
	let game = chipcore::GameState::replay(&winner.level, 0, &chipty::decode(&replay.inputs));
	assert_eq!(game.game_over_reason(), Some(chipcore::GameOverReason::LevelComplete));
}

#[test]
fn reports_sampling_and_refinement() {
	let level = template(&["#######", "#P...E#", "#.....#", "#######"]);
	let options = Options { placements: Placements::Sample(1), refine: true, ..Options::default() };
	let mut events = Vec::new();
	let winner = generate_with_progress(&level, &options, |event| events.push(event)).unwrap();
	assert_eq!(winner.actions, 6);
	assert!(matches!(events.as_slice(), [
		Progress::Searching { floor: 8, blocks: 1, count: 1 },
		Progress::Evaluated { solved: 1, .. },
		Progress::Refining { neighbors: 7, .. },
		Progress::Evaluated { solved: 7, .. },
		..
	]));
}

#[test]
fn rejects_empty_sample_before_search() {
	let options = Options { placements: Placements::Sample(0), ..Options::default() };
	assert!(generate(&corridor("#P.E#"), &options).is_err());
}

#[test]
fn ordinary_blocks_cannot_enter_dirt_but_ice_blocks_clear_it() {
	let board = Board::parse(&corridor("#PBd.E#")).unwrap();
	let mut s = board.initial.clone();
	s.step(&board.map, Dir::E).unwrap();
	assert_eq!(s, board.initial);
	s.tile_mut(s.player+1).block = Block::Ice;
	s.step(&board.map, Dir::E).unwrap();
	assert_eq!(s.tiles[s.player+1].terrain, Terrain::Floor);
}

#[test]
fn inventory_and_hazards() {
	let mut level = corridor("#Pcsf~tE#");
	level.required_chips = 1;
	assert_eq!(solve(level, &[]).0, 6);
	assert_eq!(solve(corridor("#PBb+|RLE#"), &[]).0, 7);
	for row in ["#Pft~E#", "#PbE#", "#PFE#", "#P|E#"] {
		let board = Board::parse(&corridor(row)).unwrap();
		assert!(matches!(Search::default().solve(&board, &[], 100), Outcome::Impossible));
	}
}

#[test]
fn automatic_moves_and_ice_chains_replay_in_chipcore() {
	for row in ["#PBii~E#", "#PBrr~E#", "#PII~~E#", "#PT##T.E#", "#PBT##T~E#"] {
		let (actions, replay) = solve(corridor(row), &[]);
		assert!(actions < replay.steps as usize, "{row}");
	}
	let board = Board::parse(&corridor("#PBrliE#")).unwrap();
	assert!(board.initial.clone().step(&board.map, Dir::E).is_none());
}

#[test]
fn perpendicular_force_override() {
	let level = template(&["######", "#Prr.#", "###E##", "######"]);
	assert_eq!(solve(level, &[]).0, 2);
}

#[test]
fn large_boards_and_unwalled_edges() {
	let level = corridor(&format!("P{}E", ".".repeat(80)));
	assert_eq!(Board::parse(&level).unwrap().floor.len(), 80);
	assert_eq!(solve(level, &[]).0, 81);
}

#[test]
fn ice_block_melts_in_fire_and_dirt_block_survives_it() {
	for (row, terrain, block) in [
		("#PIFE#", Terrain::Water, Block::None),
		("#PBFE#", Terrain::Fire, Block::Dirt),
	] {
		let board = Board::parse(&corridor(row)).unwrap();
		let mut state = board.initial.clone();
		state.step(&board.map, Dir::E).unwrap();
		assert_eq!(state.tiles[state.player + 1], Tile { terrain, object: Object::None, block });
	}
}

#[test]
fn walking_shares_tiles_until_something_changes() {
	let board = Board::parse(&corridor("#P.kE#")).unwrap();
	let mut state = board.initial.clone();
	state.step(&board.map, Dir::E).unwrap();
	assert!(Arc::ptr_eq(&state.tiles, &board.initial.tiles));
	state.step(&board.map, Dir::E).unwrap();
	assert!(!Arc::ptr_eq(&state.tiles, &board.initial.tiles));
}

#[test]
fn solid_wall_flick_clears_a_channel() {
	let mut level = template(&["######", "#P<~E#", "#...##", "######"]);
	let panel = level.map.legend.iter().position(|&t| t == chipty::Terrain::ThinWallW).unwrap();
	level.map.legend[panel] = chipty::Terrain::InvisibleWall;
	let (_, replay) = solve(level, &[]);
	assert_eq!(replay.bonks, 1);
}
