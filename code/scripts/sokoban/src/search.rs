use super::*;

pub enum Outcome {
	Solved(Vec<Dir>),
	Impossible,
	Cutoff,
}

// A walk changes only the player index. Intern each distinct configuration
// once, then use a bitmap of visited player positions within it. Each edge
// still represents exactly one action, including ordinary walking.
struct Layout {
	state: State,
	visited: Box<[u64]>,
}

struct Node {
	layout: usize,
	pos: Pos,
	parent: usize,
	dir: Option<Dir>,
}

#[derive(Default)]
pub struct Search {
	ids: HashMap<State, usize>,
	layouts: Vec<Layout>,
	queue: Vec<Node>,
}

impl Search {
	fn intern(&mut self, mut state: State) -> usize {
		state.player = 0;
		let id = self.layouts.len();
		*self.ids.entry(state).or_insert_with_key(|state| {
			let visited = vec![0; state.tiles.len().div_ceil(64)].into_boxed_slice();
			self.layouts.push(Layout { state: state.clone(), visited });
			id
		})
	}

	fn enqueue(&mut self, layout: usize, pos: Pos, parent: usize, dir: Option<Dir>) -> bool {
		let word = &mut self.layouts[layout].visited[pos / 64];
		let bit = 1 << (pos % 64);
		if *word & bit != 0 { return false }
		*word |= bit;
		self.queue.push(Node { layout, pos, parent, dir });
		true
	}

	pub fn solve(&mut self, board: &Board, placement: &[Pos], limit: usize) -> Outcome {
		self.queue.clear();
		// Cap the retained layout cache across placements in the same batch.
		if self.layouts.len() > limit / 8 {
			self.ids.clear();
			self.layouts.clear();
		}
		let start = board.start(placement);
		if board.bridge.as_ref().is_some_and(|b| !b.enough_blocks(&start)) {
			return Outcome::Impossible;
		}
		let pos = start.player;
		let root = self.intern(start);
		if !self.enqueue(root, pos, 0, None) { return Outcome::Impossible }
		let mut i = 0;
		while i < self.queue.len() {
			let layout = self.queue[i].layout;
			for dir in Dir::ALL {
				let state = &self.layouts[layout].state;
				let mut next = state.clone();
				next.player = self.queue[i].pos;
				let Some(action) = next.step(&board.map, dir) else { continue };
				if action.won {
					let mut path = vec![dir];
					while let Some(d) = self.queue[i].dir {
						path.push(d);
						i = self.queue[i].parent;
					}
					path.reverse();
					self.forget_unproven();
					return Outcome::Solved(path);
				}

				let pos = mem::take(&mut next.player);
				let id = if next == *state { layout } else {
					if board.bridge.as_ref().is_some_and(|b| !b.enough_blocks(&next)) { continue }
					self.intern(next)
				};
				if self.enqueue(id, pos, i, Some(dir)) && self.queue.len() > limit {
					self.forget_unproven();
					return Outcome::Cutoff;
				}
			}
			i += 1;
		}
		// Exhaustion proves every visited state is a dead end for this template.
		Outcome::Impossible
	}

	fn forget_unproven(&mut self) {
		for node in &self.queue {
			self.layouts[node.layout].visited[node.pos / 64] &= !(1 << (node.pos % 64));
		}
	}
}

pub fn choose(n: u32, k: u32) -> Option<u64> {
	if k > n { return Some(0) }
	let mut total = 1u128;
	for i in 0..k.min(n - k) {
		total = total * (n - i) as u128 / (i + 1) as u128;
		if total > u64::MAX as u128 { return None }
	}
	Some(total as u64)
}

// Unrank a combination in row order without materializing the search space.
pub fn placement(floor: &[Pos], mut k: u32, mut rank: u64) -> Vec<Pos> {
	let mut n = floor.len() as u32;
	let mut result = Vec::with_capacity(k as usize);
	for &p in floor {
		if k == 0 { break }
		n -= 1;
		let skip = choose(n, k).unwrap();
		if rank < skip { continue }
		rank -= skip;
		result.push(p);
		k -= 1;
	}
	result
}

// Floyd's sampling algorithm chooses distinct ranks, even near exhaustion.
pub fn sample(total: u64, count: u64, seed: u64) -> Vec<u64> {
	let mut rng = urandom::seeded(seed);
	let mut seen = HashSet::new();
	(total - count..total).map(|i| {
		let rank = rng.uniform(0..=i);
		if seen.insert(rank) { rank }
		else { seen.insert(i); i }
	}).collect()
}
