//! Generate Sokoban block placements and verify the winning replay in chipcore.
use std::{iter, mem, sync, time};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use rayon::prelude::*;
use cvmath::Vec2i;

mod board;
mod bridge;
mod search;
mod replay;
mod sim;

use self::board::*;
use self::bridge::*;
use self::search::*;
use self::sim::*;

/// Which starting block placements to try.
#[derive(Clone, Copy, Debug)]
pub enum Placements {
	/// Try up to 1,000 placements, or all placements for small bridge puzzles.
	Auto,
	All,
	/// Sample up to this many placements. The count must be positive.
	Sample(u64),
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
	/// Number of new dirt blocks. Use `Some(0)` to solve without adding blocks.
	/// `None` uses the estimated bridge requirement, with a minimum of one.
	pub blocks: Option<u32>,
	pub placements: Placements,
	/// Improve a sampled result by relocating one block at a time.
	pub refine: bool,
	pub seed: u64,
	/// Maximum number of visited states per placement.
	pub max_states: usize,
}

impl Default for Options {
	fn default() -> Self {
		Options { blocks: None, placements: Placements::Auto, refine: false, seed: 1, max_states: 1_000_000 }
	}
}

#[derive(Debug)]
pub struct Winner {
	/// Row-major tile indices of the added blocks.
	pub placement: Vec<usize>,
	/// Length of the shortest solution in the simulator.
	pub actions: usize,
	/// Generated level with the verified replay.
	pub level: chipty::LevelDto,
}

/// Search progress reported on the calling thread.
#[derive(Clone, Copy, Debug)]
pub enum Progress {
	Searching { floor: u32, blocks: u32, count: u64 },
	Refining { neighbors: usize, actions: usize },
	Evaluated { solved: u64, exhausted: u64, cutoffs: u64, rejected: u64, elapsed: time::Duration },
}

fn evaluate(
	board: &Board, level: &chipty::LevelDto, count: u64, limit: usize,
	progress: &mut impl FnMut(Progress), candidate: impl Fn(u64) -> Vec<Pos> + Sync,
) -> Option<Winner> {
	let start = time::Instant::now();
	let best = sync::Mutex::new(None::<Winner>);
	// Fixed batches make results independent of worker count, including with cutoffs.
	let batch = count.div_ceil(32).min(2048);
	let (solved, cutoffs, rejected) = (0..count.div_ceil(batch)).into_par_iter()
		.map(|chunk| {
			let mut search = Search::default();
			let (mut solved, mut cutoffs, mut rejected) = (0u64, 0u64, 0u64);
			for i in chunk * batch..count.min((chunk + 1) * batch) {
				let placement = candidate(i);
				match search.solve(board, &placement, limit) {
					Outcome::Solved(path) => {
						solved += 1;
						let mut best = best.lock().unwrap();
						if best.as_ref().is_some_and(|w| (w.actions, &w.placement) >= (path.len(), &placement)) { continue }
						let mut output = level.clone();
						board.place(&mut output, &placement);
						// Approximate slides can produce false positives. Never let one
						// displace a verified solution or terminate the entire search.
						let Some(replay) = replay::verify(&output, board, &placement, &path) else {
							rejected += 1;
							continue;
						};
						output.replays = Some(vec![replay]);
						*best = Some(Winner { placement, actions: path.len(), level: output });
					}
					Outcome::Cutoff => cutoffs += 1,
					Outcome::Impossible => {}
				}
			}
			(solved, cutoffs, rejected)
		})
		.reduce(|| (0, 0, 0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
	progress(Progress::Evaluated {
		solved, exhausted: count - solved - cutoffs, cutoffs, rejected, elapsed: start.elapsed(),
	});
	best.into_inner().unwrap()
}

/// Find the hardest verified placement among the candidates.
/// Returns an error for invalid templates or options, or if no solution verifies.
pub fn generate(level: &chipty::LevelDto, options: &Options) -> Result<Winner, String> {
	generate_with_progress(level, options, |_| {})
}

/// Like [`generate`], reporting the start and results of each search round.
pub fn generate_with_progress(level: &chipty::LevelDto, options: &Options, mut progress: impl FnMut(Progress)) -> Result<Winner, String> {
	let board = Board::parse(level)?;
	let fixed = board.initial.tiles.iter().filter(|t| t.block != Block::None).count() as u32;
	let need = board.bridge.as_ref().map_or(0, |b| b.min_fills.saturating_sub(fixed));
	let blocks = options.blocks.unwrap_or(need.max(1));
	let floor = board.floor.len() as u32;
	if blocks > floor || blocks < need {
		return Err(format!("Need at least {need} new blocks for water, with {floor} free floor tiles"));
	}
	let total = search::choose(floor, blocks);
	let limit = options.max_states;
	if limit == 0 { return Err("State limit must be positive".into()) }
	let seed = options.seed;
	let available = total.unwrap_or(u64::MAX);
	let count = match options.placements {
		Placements::All => total.ok_or("Too many combinations for --all. Use --samples")?,
		Placements::Sample(0) => return Err("Sample count must be positive".into()),
		Placements::Sample(n) => available.min(n),
		Placements::Auto if available <= 150_000 && board.bridge.is_some() => available,
		Placements::Auto => available.min(1000),
	};
	progress(Progress::Searching { floor, blocks, count });
	let mut winner = if let Some(total) = total {
		let ranks = (count < total).then(|| search::sample(total, count, seed));
		evaluate(&board, level, count, limit, &mut progress, |i| {
			let rank = ranks.as_ref().map_or(i, |v| v[i as usize]);
			search::placement(&board.floor, blocks, rank)
		})
	}
	else {
		// Even when the combination count exceeds u64 we can sample the floor directly.
		evaluate(&board, level, count, limit, &mut progress, |i| {
			let mut positions = board.floor.clone();
			urandom::seeded(seed.wrapping_add(i)).shuffle(&mut positions);
			positions.truncate(blocks as usize);
			positions.sort_unstable();
			positions
		})
	}.ok_or("No verified solution found. Try more samples, a higher state limit or another block count")?;
	if options.refine && Some(count) != total {
		loop {
			let free: Vec<_> = board.floor.iter().copied().filter(|p| winner.placement.binary_search(p).is_err()).collect();
			let neighbors = free.len() * winner.placement.len();
			progress(Progress::Refining { neighbors, actions: winner.actions });
			let Some(next) = evaluate(&board, level, neighbors as u64, limit, &mut progress, |i| {
				let mut v = winner.placement.clone();
				v[i as usize / free.len()] = free[i as usize % free.len()];
				v.sort_unstable();
				v
			}) else { break };
			if next.actions <= winner.actions { break }
			winner = next;
		}
	}
	Ok(winner)
}

#[cfg(test)]
mod tests;
