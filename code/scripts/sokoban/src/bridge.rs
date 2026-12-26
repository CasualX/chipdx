use super::*;

fn bits(mut mask: u64) -> impl Iterator<Item = u64> {
	iter::from_fn(move || {
		if mask == 0 { return None }
		let bit = mask.isolate_lowest_one();
		mask ^= bit;
		Some(bit)
	})
}

// Optional lower bounds for compact, static bridges. The simulator never
// depends on these masks and bypasses them when the assumptions don't hold.
#[derive(Default)]
pub struct Bridge {
	shift: [u32; 4],
	player: u64,
	water: u64,
	exit: u64,
	walk: [u64; 4],
	push: [u64; 4],
	supply: Vec<(u64, u64)>,
	positions: Vec<(usize, u64)>,
	pub min_fills: u32,
}

impl Bridge {
	pub fn new(map: &Map, state: &State) -> Option<Bridge> {
		use Terrain::*;
		let mut left = map.width;
		let mut top = map.height;
		let mut right = 0;
		let mut bottom = 0;
		for (p, tile) in state.tiles.iter().enumerate() {
			if tile.terrain == Wall && tile.block != Block::None { return None }
			if tile.terrain == Wall { continue }
			if tile.block == Block::Ice || tile.object == Object::Flippers || tile.terrain.ice()
				|| tile.terrain.force().is_some() || matches!(tile.terrain, Teleport | LilyPad | ToggleWall | ToggleFloor) {
				return None;
			}
			left = left.min(p % map.width);
			right = right.max(p % map.width);
			top = top.min(p / map.width);
			bottom = bottom.max(p / map.width);
		}
		let width = right + 1 - left;
		if width * (bottom + 1 - top) > 64 { return None }
		let mut b = Self { shift: [(-(width as i32)) as u32, 1, width as u32, 63], ..Self::default() };
		let mut tiles = 0;
		let mut edges = [0; 4];
		for (p, tile) in state.tiles.iter().enumerate() {
			if tile.terrain == Wall { continue }
			let bit = 1 << ((p / map.width - top) * width + (p % map.width - left));
			b.positions.push((p, bit));
			tiles |= bit;
			if p == state.player { b.player = bit; }
			if tile.terrain == Water { b.water |= bit; }
			if tile.terrain == Exit { b.exit |= bit; }
			for dir in Dir::ALL {
				if tile.terrain.panel(dir) || map.next(p, dir).is_none_or(|q| state.tiles[q].terrain == Wall) {
					edges[dir as usize] |= bit;
				}
			}
		}
		if b.water == 0 { return None }
		for d in 0..4 {
			let opposite = d ^ 2;
			let leave = tiles & !edges[d];
			b.walk[d] = leave & b.step(tiles & !edges[opposite], opposite);
			b.push[d] = leave & !b.exit & b.step(b.walk[d] & b.step(!b.exit, opposite), opposite);
		}
		b.prepare_supply();
		b.min_fills = b.minimum_water()?;
		(b.min_fills != 0).then_some(b)
	}

	// Edge masks exclude wraparound before rotating the bitboard.
	fn step(&self, mask: u64, dir: usize) -> u64 {
		mask.rotate_left(self.shift[dir])
	}

	fn walk(&self, mask: u64, dir: usize) -> u64 {
		self.step(mask & self.walk[dir], dir)
	}

	fn flood(&self, mut region: u64, blocked: u64) -> u64 {
		loop {
			let next = region | ((self.walk(region, 0) | self.walk(region, 1) |
				self.walk(region, 2) | self.walk(region, 3)) & !blocked);
			if next == region { return region }
			region = next;
		}
	}

	// Relax the level by making locks passable and supplying unlimited blocks.
	// Even then some support squares (e.g. behind thin walls) stay unreachable.
	fn prepare_supply(&mut self) {
		let mut water = self.water;
		loop {
			let reach = self.flood(self.player, water);
			let mut fill = 0;
			for d in 0..4 {
				let blocks = self.step(reach & self.push[d], d) & !water;
				fill |= self.step(blocks, d) & water;
			}
			if fill == 0 {
				for mask in &mut self.push { *mask &= reach; }
				break;
			}
			water &= !fill;
		}

		// Reverse pushes find all possible sources for the bridge. Repeat with
		// each destination omitted to detect blocks competing for a single sink.
		let targets = self.water & !water;
		let all = self.sources(targets);
		self.supply.push((all, 0));
		for omit in bits(targets) {
			let sources = self.sources(targets ^ omit);
			if sources != all { self.supply.push((sources, omit)); }
		}
	}

	fn sources(&self, mut live: u64) -> u64 {
		loop {
			let old = live;
			for d in 0..4 {
				live |= self.step(self.push[d], d) & self.step(live, d ^ 2);
			}
			if live == old { return live }
		}
	}

	pub fn enough_blocks(&self, s: &State) -> bool {
		let mut water = 0u64;
		let mut blocks = 0u64;
		for &(p, bit) in &self.positions {
			if s.tiles[p].block != Block::None { blocks |= bit; }
			if s.tiles[p].terrain == Terrain::Water { water |= bit; }
		}
		let filled = (self.water ^ water).count_ones();
		self.supply.iter().all(|&(sources, omit)| {
			filled + (blocks & sources).count_ones() + (water & omit).count_ones() >= self.min_fills
		})
	}

	// Lower bound with unlimited blocks on any dry tile and all locks open.
	// Keep the support square requirement so turning a corner over water
	// still requires building the bridge behind the turn.
	fn minimum_water(&self) -> Option<u32> {
		let mut layer = HashSet::from([self.water]);
		for depth in 0..=self.water.count_ones() {
			if layer.len() > 4096 { return Some(depth) }
			let mut next = HashSet::new();
			for water in layer {
				let reach = self.flood(self.player, water);
				if reach & self.exit != 0 { return Some(depth) }
				for d in 0..4 {
					let blocks = self.step(reach & self.push[d], d) & !water;
					for fill in bits(self.step(blocks, d) & water) {
						next.insert(water ^ fill);
					}
				}
			}
			layer = next;
		}
		None
	}
}
