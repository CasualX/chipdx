use std::{fs, path::Path};

fn run_game(game: &mut chipcore::GameState, inputs: &[u8]) -> i32 {
	let mut i = 0;
	while i < inputs.len() {
		if game.is_game_over() {
			break;
		}
		game.tick(&chipcore::Input::decode(inputs[i]));
		i += 1;
	}
	(inputs.len() - i) as i32
}

fn test_replay(level: &chipty::LevelDto, replay: &chipty::ReplayDto) -> chipcore::GameState {
	let seed: u64 = u64::from_str_radix(&replay.seed, 16).unwrap();

	let mut game = chipcore::GameState::default();
	game.parse(level, chipcore::RngSeed::Manual(seed));

	let inputs = chipty::decode(&replay.inputs);
	let add = run_game(&mut game, &inputs);

	assert!(game.is_game_over(), "Expected game over at end of replay");
	assert_eq!(game.time + add, replay.ticks, "Tick count mismatch");
	assert_eq!(game.ps.bonks, replay.bonks, "Bonk count mismatch");
	game
}

#[test]
fn lily_marshes() {
	let dir = Path::new("../../levelsets/lily-marshes");
	let index: chipty::LevelSetDto = serde_json::from_slice(&fs::read(dir.join("index.json")).unwrap()).unwrap();
	assert!(!index.levels.is_empty());
	for entry in index.levels {
		let level = match entry {
			chipty::LevelRef::Direct(level) => level,
			chipty::LevelRef::Indirect(path) => serde_json::from_slice(&fs::read(dir.join(path)).unwrap()).unwrap(),
		};
		let replays = level.replays.as_deref().unwrap_or_default();
		assert!(!replays.is_empty(), "{} has no embedded solution", level.name);
		for (i, replay) in replays.iter().enumerate() {
			eprintln!("Playing {} replay {}", level.name, i + 1);
			let mut game = test_replay(&level, replay);
			assert!(game.events.take().contains(&chipcore::GameEvent::GameOver {
				reason: chipcore::GameOverReason::LevelComplete,
			}), "{} replay {} did not complete the level", level.name, i + 1);
			assert_eq!(game.ps.steps, replay.steps, "Step count mismatch in {}", level.name);
		}
	}
}

#[test]
fn test_levels() {
	for entry in fs::read_dir("tests/levels").unwrap() {
		let entry = entry.unwrap();
		let path = entry.path();
		if path.extension().and_then(|s| s.to_str()) == Some("json") {
			let level_data = fs::read_to_string(&path).unwrap();
			let level: chipty::LevelDto = serde_json::from_str(&level_data).unwrap();
			if let Some(replays) = &level.replays {
				eprintln!("Playing: \x1b[32m{}\x1b[m", level.name);
				for replay in replays {
					test_replay(&level, replay);
				}
			}
		}
	}
}
