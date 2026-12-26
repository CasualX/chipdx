use std::{fs, process};
use std::path::PathBuf;

fn report(progress: sokoban::Progress) {
	match progress {
		sokoban::Progress::Searching { floor, blocks, count } =>
			eprintln!("{floor} empty floor tiles, adding {blocks} blocks. Trying {count} placements"),
		sokoban::Progress::Refining { neighbors, actions } =>
			eprintln!("Trying {neighbors} neighbors of the {actions}-action layout"),
		sokoban::Progress::Evaluated { solved, exhausted, cutoffs, rejected, elapsed } =>
			eprintln!("{solved} simulated solutions, {exhausted} exhausted, {cutoffs} cutoffs, {rejected} contenders failed replay in {elapsed:.2?}"),
	}
}

fn run() -> Result<(), String> {
	let args = clap::command!()
		.about("Find a block placement maximizing minimum player actions to the exit")
		.arg(clap::arg!(<LEVEL> "Level JSON template").value_parser(clap::value_parser!(PathBuf)))
		.arg(clap::arg!(-o --output <FILE> "Write a new level file (default stdout)").value_parser(clap::value_parser!(PathBuf)))
		.arg(clap::arg!(-b --blocks <N> "Number of dirt blocks to add (0 solves the template)").value_parser(clap::value_parser!(u32)))
		.arg(clap::arg!(--all "Enumerate all placements for this block count").conflicts_with("samples"))
		.arg(clap::arg!(--samples <N> "Distinct random placements to try").value_parser(clap::value_parser!(u64).range(1..)))
		.arg(clap::arg!(--refine "After sampling, repeatedly try relocating one block to improve the winner"))
		.arg(clap::arg!(--seed <N> "Random seed").value_parser(clap::value_parser!(u64)).default_value("1"))
		.arg(clap::arg!(--"max-states" <N> "State limit per placement").value_parser(clap::value_parser!(usize)).default_value("1000000"))
		.get_matches();
	let input = args.get_one::<PathBuf>("LEVEL").unwrap();
	let level = serde_json::from_slice::<chipty::LevelDto>(&fs::read(input).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
	let output = args.get_one::<PathBuf>("output");
	if output.is_some_and(|p| p.exists()) { return Err("Output already exists, choose a new path".into()) }
	let options = sokoban::Options {
		blocks: args.get_one::<u32>("blocks").copied(),
		placements: if args.get_flag("all") { sokoban::Placements::All }
			else if let Some(&n) = args.get_one::<u64>("samples") { sokoban::Placements::Sample(n) }
			else { sokoban::Placements::Auto },
		refine: args.get_flag("refine"),
		seed: *args.get_one::<u64>("seed").unwrap(),
		max_states: *args.get_one::<usize>("max-states").unwrap(),
	};
	let winner = sokoban::generate_with_progress(&level, &options, report)?;
	eprintln!("Best minimum actions: {}. Verified {} steps in chipcore", winner.actions, winner.level.replays.as_ref().unwrap()[0].steps);
	let json = serde_json::to_string(&winner.level).map_err(|e| e.to_string())?;
	if let Some(output) = output {
		use std::io::Write;
		let mut file = fs::File::create_new(output).map_err(|e| e.to_string())?;
		file.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
	}
	else { println!("{json}"); }
	Ok(())
}

fn main() -> process::ExitCode {
	match run() {
		Ok(()) => process::ExitCode::SUCCESS,
		Err(e) => {
			eprintln!("Error: {e}");
			process::ExitCode::FAILURE
		}
	}
}
