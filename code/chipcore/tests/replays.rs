use std::{fs, path::Path};

fn check(level: &chipty::LevelDto, replay: &chipty::ReplayDto) -> Result<(), String> {
	let seed = u64::from_str_radix(&replay.seed, 16).map_err(|err| format!("Invalid seed: {err}"))?;
	let inputs = chipty::try_decode(&replay.inputs).ok_or("Invalid encoded replay inputs")?;
	let game = chipcore::GameState::replay(level, seed, &inputs);
	let reason = game.game_over_reason();
	if reason != Some(chipcore::GameOverReason::LevelComplete) {
		return Err(format!("Expected LevelComplete, got {reason:?} at tick {} of {}", game.time, inputs.len()));
	}
	if game.time != replay.ticks || inputs.len() != game.time as usize {
		return Err(format!("Finished at tick {}, recorded {} ticks and {} inputs", game.time, replay.ticks, inputs.len()));
	}
	Ok(())
}

fn test_levelset(name: &str, minimum_coverage: usize) {
	let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../levelsets").join(name);
	let index = fs::read(dir.join("index.json")).unwrap();
	let set: chipty::LevelSetDto = serde_json::from_slice(&index).unwrap();
	let mut failures = 0;
	let mut covered = 0;
	let count = set.levels.len();
	for (i, entry) in set.levels.into_iter().enumerate() {
		let level = match entry {
			chipty::LevelRef::Direct(level) => level,
			chipty::LevelRef::Indirect(path) => {
				let path = dir.join(path);
				let data = fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
				serde_json::from_slice(&data).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
			}
		};
		let replays = level.replays.as_deref().unwrap_or_default();
		if replays.is_empty() {
			continue;
		}
		covered += 1;
		for (j, replay) in replays.iter().enumerate() {
			if let Err(err) = check(&level, replay) {
				eprintln!("{name} level {} ({:?}), replay {}: {err}", i + 1, level.name, j + 1);
				failures += 1;
			}
		}
	}
	eprintln!("{name}: {covered}/{count} levels with replays");
	assert_eq!(failures, 0, "{name}: {failures} replay(s) failed");
	assert!(covered >= minimum_coverage, "{name}: expected at least {minimum_coverage} levels with replays");
}

#[test]
fn cc1() {
	test_levelset("cc1", 148);
}

#[test]
fn cclp1() {
	test_levelset("cclp1", 149);
}

#[test]
fn cclp2() {
	test_levelset("cclp2", 149);
}

#[test]
fn cclp3() {
	test_levelset("cclp3", 140);
}

#[test]
fn cclp4() {
	test_levelset("cclp4", 74);
}

#[test]
fn cclp5() {
	test_levelset("cclp5", 40);
}

#[test]
fn wocc1() {
	test_levelset("WoCC1", 48);
}
