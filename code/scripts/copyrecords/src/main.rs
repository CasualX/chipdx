use std::collections::BTreeMap;
use std::{fs, io, path::{Path, PathBuf}};
use serde_json::Value;

const LEVELSETS: &[&str] = &["cc1", "cclp1", "cclp2", "cclp3", "cclp4", "cclp5", "WoCC1"];

fn level_number(set: &str, path: &Path) -> Option<u32> {
	let name = path.file_name()?.to_str()?;
	// Older saves include a levelset prefix, e.g. CCLP1.level21.attempt1.json.
	let (prefix, rest) = name.split_once('.')?;
	let name = if prefix.eq_ignore_ascii_case(set) { rest } else { name };
	let (level, attempt) = name.strip_prefix("level")?.strip_suffix(".json")?.split_once(".attempt")?;
	attempt.parse::<u32>().ok()?;
	level.parse().ok()
}

// Score both old records and new attempts using the current engine's finish time.
fn measure_run(level: &chipty::LevelDto, replay: &chipty::ReplayDto) -> Result<chipcore::GameState, String> {
	let seed = u64::from_str_radix(&replay.seed, 16).map_err(|err| format!("Invalid seed: {err}"))?;
	let inputs = chipty::try_decode(&replay.inputs).ok_or("Invalid encoded replay inputs")?;
	let game = chipcore::GameState::replay(level, seed, &inputs);
	match game.game_over_reason() {
		Some(chipcore::GameOverReason::LevelComplete) => Ok(game),
		Some(reason) => Err(format!("Game ended at tick {} with {reason:?}", game.time)),
		None => Err(format!("Replay ended at tick {} without completing the level", game.time)),
	}
}

fn load_record(path: &Path, level: &chipty::LevelDto) -> Result<(chipcore::GameState, f32), String> {
	let data = fs::read(path).map_err(|err| err.to_string())?;
	let replay: chipty::ReplayDto = serde_json::from_slice(&data).map_err(|err| err.to_string())?;
	let game = measure_run(level, &replay)?;
	Ok((game, replay.realtime))
}

fn solution(mut replay: chipty::ReplayDto) -> chipty::ReplayDto {
	replay.level_name = None;
	replay.date = None;
	replay.attempts = 0;
	replay.unpauses = 0;
	replay.warps_set = 0;
	replay.warps_used = 0;
	return replay;
}

fn update_level(path: &Path, attempts: &[PathBuf], dry_run: bool) -> io::Result<()> {
	let data = fs::read(path)?;
	let level: chipty::LevelDto = serde_json::from_slice(&data)?;
	let existing = level.replays.as_deref().and_then(|r| r.first());
	let mut best_ticks = existing.and_then(|record| {
		measure_run(&level, record)
			.map_err(|err| eprintln!("{}: invalid embedded record: {err}", path.display()))
			.ok().map(|game| game.time)
	}).unwrap_or(i32::MAX);

	let mut best = None;
	for attempt in attempts {
		match load_record(attempt, &level) {
			Ok((game, realtime)) if game.time < best_ticks => {
				best_ticks = game.time;
				best = Some((game, realtime));
			}
			Ok(_) => {}
			Err(err) => eprintln!("Skipping {}: {err}", attempt.display()),
		}
	}
	let Some((game, realtime)) = best else { return Ok(()) };
	if !dry_run {
		let replay = solution(game.save_replay(realtime));
		// Serialize the f32 directly so converting to Value doesn't expand its decimal representation.
		let record = serde_json::from_slice(&serde_json::to_vec(&replay)?)?;
		// Keep unrelated fields (including those outside LevelDto) and alternate solutions.
		let mut json: Value = serde_json::from_slice(&data)?;
		if existing.is_some() {
			json["replays"][0] = record;
		}
		else {
			json["replays"] = Value::Array(vec![record]);
		}
		fs::write(path, serde_json::to_vec(&json)?)?;
	}
	let action = if dry_run { "Would update" } else { "Updated" };
	println!("{action} {}: {best_ticks} ticks", path.display());
	Ok(())
}

fn main() -> io::Result<()> {
	let matches = clap::command!()
		.about("Copy faster, verified local saves into level files")
		.arg(clap::arg!(--"dry-run" "Report updates without writing level files"))
		.get_matches();
	let dry_run = matches.get_flag("dry-run");
	for set in LEVELSETS {
		let saves = Path::new("save").join(set).join("replay");
		let entries = match fs::read_dir(&saves) {
			Ok(entries) => entries,
			Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
			Err(err) => return Err(err),
		};
		let mut records = BTreeMap::<u32, Vec<PathBuf>>::new();
		for entry in entries {
			let path = entry?.path();
			if let Some(id) = level_number(set, &path) {
				records.entry(id).or_default().push(path);
			}
		}

		for (id, mut attempts) in records {
			attempts.sort();
			let path = PathBuf::from(format!("levelsets/{set}/lv/level{id}.json"));
			if !path.is_file() {
				eprintln!("Skipping missing level {}", path.display());
				continue;
			}
			update_level(&path, &attempts, dry_run)
				.map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))?;
		}
	}
	Ok(())
}
