//! Untimed puzzle rules. One search edge is a directional action plus its forced movement.
use super::*;

pub type Pos = usize;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Dir { N, E, S, W }

impl Dir {
	pub const ALL: [Dir; 4] = [Dir::N, Dir::E, Dir::S, Dir::W];
	pub fn back(self) -> Dir { Self::ALL[self as usize ^ 2] }
	fn perpendicular(self, other: Dir) -> bool { self != other && self != other.back() }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum Terrain {
	#[default] Floor, Gravel, Wall, Exit, DoorRed, DoorBlue, DoorYellow, DoorGreen,
	Water, LilyPad, Fire, Dirt, FakeBlueWall, RecessedWall,
	ThinWallN, ThinWallE, ThinWallS, ThinWallW, ThinWallNE, ThinWallNW, ThinWallSE, ThinWallSW, ThinWallH, ThinWallV,
	Ice, IceNW, IceNE, IceSW, IceSE, ForceN, ForceE, ForceS, ForceW,
	ToggleWall, ToggleFloor, GreenButton, BrownButton, Trap, ReleasedTrap, Teleport,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum Object {
	#[default] None, Chip, Socket, RedKey, BlueKey, YellowKey, GreenKey,
	Flippers, FireBoots, IceSkates, SuctionBoots, Thief, Bomb,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
#[repr(u8)]
pub enum Block {
	#[default] None, Dirt, Ice,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct Tile {
	pub terrain: Terrain,
	pub object: Object,
	pub block: Block,
}

const FLIPPERS: u8 = 1;
const FIRE_BOOTS: u8 = 2;
const SKATES: u8 = 4;
const SUCTION: u8 = 8;
const GREEN: usize = 3;

impl Terrain {
	pub fn panel(self, d: Dir) -> bool {
		use Terrain::*;
		match d {
			Dir::N => matches!(self, ThinWallN | ThinWallNW | ThinWallNE | ThinWallH | IceNW | IceNE),
			Dir::E => matches!(self, ThinWallE | ThinWallNE | ThinWallSE | ThinWallV | IceNE | IceSE),
			Dir::S => matches!(self, ThinWallS | ThinWallSW | ThinWallSE | ThinWallH | IceSW | IceSE),
			Dir::W => matches!(self, ThinWallW | ThinWallNW | ThinWallSW | ThinWallV | IceNW | IceSW),
		}
	}

	pub fn ice(self) -> bool {
		matches!(self, Self::Ice | Self::IceNW | Self::IceNE | Self::IceSW | Self::IceSE)
	}

	// Corners have exactly two open edges. Reflect back through the entry if blocked.
	fn slide(self, incoming: Dir) -> Dir {
		if !self.panel(incoming) { return incoming }
		Dir::ALL.into_iter().find(|&d| d != incoming.back() && !self.panel(d)).unwrap()
	}

	pub fn force(self) -> Option<Dir> {
		match self {
			Self::ForceN => Some(Dir::N), Self::ForceE => Some(Dir::E),
			Self::ForceS => Some(Dir::S), Self::ForceW => Some(Dir::W),
			_ => None,
		}
	}

	fn door(self) -> Option<usize> {
		match self {
			Self::DoorRed => Some(0), Self::DoorBlue => Some(1),
			Self::DoorYellow => Some(2), Self::DoorGreen => Some(GREEN),
			_ => None,
		}
	}
}

#[derive(Debug)]
pub struct Map {
	pub width: usize,
	pub height: usize,
	pub required_chips: u16,
	pub traps: Vec<(Pos, Pos)>,
	pub teleports: Vec<Pos>,
}

impl Map {
	pub fn next(&self, p: Pos, d: Dir) -> Option<Pos> {
		match d {
			Dir::N => p.checked_sub(self.width),
			Dir::E => (!(p + 1).is_multiple_of(self.width)).then_some(p + 1),
			Dir::S => (p + self.width < self.width * self.height).then_some(p + self.width),
			Dir::W => (!p.is_multiple_of(self.width)).then(|| p - 1),
		}
	}
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct State {
	// Walking usually only changes player. Share the tile array until an interaction.
	pub tiles: Arc<[Tile]>,
	pub player: Pos,
	pub keys: [u16; 4],
	pub boots: u8,
	pub chips: u16,
	pub toggled: bool,
	pub can_override: bool,
	pub start_recessed: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Action {
	// Used only to schedule neutral inputs when validating the path.
	pub automatic: usize,
	pub slides: usize,
	pub won: bool,
}

impl State {
	pub fn new(tiles: Vec<Tile>, player: Pos) -> State {
		State {
			start_recessed: tiles[player].terrain == Terrain::RecessedWall,
			tiles: tiles.into(), player, keys: [0; 4], boots: 0, chips: 0, toggled: false, can_override: false,
		}
	}

	pub fn tile_mut(&mut self, pos: Pos) -> &mut Tile {
		&mut Arc::make_mut(&mut self.tiles)[pos]
	}

	fn occupied(&self, pos: Pos) -> bool {
		self.player == pos || self.tiles[pos].block != Block::None || self.tiles[pos].object != Object::None
	}

	fn trapped(&self, map: &Map, pos: Pos) -> bool {
		self.tiles[pos].terrain == Terrain::Trap && !map.traps.iter().any(|&(button, trap)| trap == pos && self.occupied(button))
	}

	fn solid(&self, tile: Terrain) -> bool {
		match tile {
			Terrain::Wall => true,
			Terrain::ToggleWall => !self.toggled,
			Terrain::ToggleFloor => self.toggled,
			_ => false,
		}
	}

	/// Apply to a disposable successor. Death, a softlock or an unsupported
	/// forced cycle discards the successor. A bonk can still move a block.
	pub fn step(&mut self, map: &Map, input: Dir) -> Option<Action> {
		let mut turn = Turn { s: self, map, moving: VecDeque::new(), action: Action::default(), dead: false };
		turn.run(input)
	}
}

struct Turn<'a> {
	s: &'a mut State,
	map: &'a Map,
	moving: VecDeque<(Pos, Dir)>,
	action: Action,
	dead: bool,
}

impl Turn<'_> {
	fn run(&mut self, input: Dir) -> Option<Action> {
		let terrain = self.s.tiles[self.s.player].terrain;
		let mut dir = input;
		let mut forced = false;
		let mut moved = false;
		if let Some(force) = terrain.force().filter(|_| self.s.boots & SUCTION == 0) {
			if self.s.can_override && input.perpendicular(force) {
				moved = self.move_player(self.s.player, input);
			}
			if !moved { dir = force; forced = true; }
		}
		if !moved { moved = self.move_player(self.s.player, dir); }
		loop {
			self.settle_blocks()?;
			if self.dead { return None }
			let t = self.s.tiles[self.s.player].terrain;
			self.s.can_override = forced && t.force().is_some() && self.s.boots & SUCTION == 0;
			if self.action.won || !moved { break }
			let pos = self.s.player;
			if t.ice() && self.s.boots & SKATES == 0 {
				let slide = t.slide(dir);
				if self.move_player(pos, slide) { dir = slide; }
				else {
					dir = dir.back();
					if !self.move_player(pos, dir) { return None }
				}
				forced = true;
			}
			else if let Some(force) = t.force().filter(|_| self.s.boots & SUCTION == 0 && !forced) {
				dir = force;
				moved = self.move_player(pos, dir);
				forced = true;
			}
			else if t == Terrain::Teleport {
				if !self.teleport(pos, dir, true) {
					dir = dir.back();
					if !self.move_player(pos, dir) { return None }
				}
			}
			else { break }
			self.action.automatic += 1;
			if self.action.automatic > self.s.tiles.len() * 4 { return None }
		}
		Some(self.action)
	}

	// The exit square of a teleport can differ from the actual source.
	fn move_player(&mut self, from: Pos, d: Dir) -> bool {
		use Terrain::*;
		let old = self.s.player;
		if self.s.trapped(self.map, old) || self.s.tiles[old].terrain.panel(d) { return false }
		let Some(to) = self.map.next(from, d) else { return false };
		let tile = self.s.tiles[to];
		let mut blocked = self.s.solid(tile.terrain) || tile.terrain.panel(d.back());
		if let Some(color) = tile.terrain.door() {
			if self.s.keys[color] == 0 { blocked = true; }
			else {
				if color != GREEN { self.s.keys[color] -= 1; }
				self.s.tile_mut(to).terrain = Floor;
			}
		}
		// An entry panel permits flicking the block without entering its square.
		if tile.block != Block::None && !self.move_block(to, to, d) { return false }
		if blocked { return false }
		if tile.object == Object::Socket && self.s.chips < self.map.required_chips { return false }

		self.s.player = to;
		match self.s.tiles[old].terrain {
			LilyPad => self.s.tile_mut(old).terrain = Water,
			ReleasedTrap => self.s.tile_mut(old).terrain = Trap,
			RecessedWall if !self.s.start_recessed => self.s.tile_mut(old).terrain = Wall,
			_ => {}
		}
		self.s.start_recessed = false;
		self.pickup(to);
		match self.s.tiles[to].terrain {
			Water if self.s.boots & FLIPPERS == 0 => self.dead = true,
			Fire if self.s.boots & FIRE_BOOTS == 0 => self.dead = true,
			Dirt | FakeBlueWall => self.s.tile_mut(to).terrain = Floor,
			GreenButton => self.s.toggled ^= true,
			BrownButton => self.press(to),
			Exit => self.action.won = true,
			_ => {}
		}
		true
	}

	// A button press releases the current occupant until it leaves the trap,
	// even if Chip subsequently walks off the button to push from another side.
	fn press(&mut self, pos: Pos) {
		for &(button, trap) in &self.map.traps {
			if button == pos && (self.s.tiles[trap].block != Block::None || self.s.player == trap) {
				self.s.tile_mut(trap).terrain = Terrain::ReleasedTrap;
			}
		}
	}

	fn pickup(&mut self, pos: Pos) {
		use Object::*;
		match self.s.tiles[pos].object {
			None => return,
			Chip => self.s.chips += 1,
			Socket => {}
			RedKey => self.s.keys[0] += 1,
			BlueKey => self.s.keys[1] += 1,
			YellowKey => self.s.keys[2] += 1,
			GreenKey => self.s.keys[GREEN] += 1,
			Flippers => self.s.boots |= FLIPPERS,
			FireBoots => self.s.boots |= FIRE_BOOTS,
			IceSkates => self.s.boots |= SKATES,
			SuctionBoots => self.s.boots |= SUCTION,
			Thief => { self.s.boots = 0; return }
			Bomb => { self.dead = true; return }
		}
		self.s.tile_mut(pos).object = None;
	}

	// Check the entire chain before moving the farthest ice block first.
	fn move_block(&mut self, start: Pos, from: Pos, d: Dir) -> bool {
		use Terrain::*;
		let mut pos = start;
		let mut origin = from;
		let mut chain = Vec::new();
		loop {
			let block = self.s.tiles[pos].block;
			if self.s.trapped(self.map, pos) || self.s.tiles[pos].terrain.panel(d) { return false }
			let Some(to) = self.map.next(origin, d) else { return false };
			let tile = self.s.tiles[to];
			let t = tile.terrain;
			if self.s.solid(t) || t.door().is_some() || t.panel(d.back())
				|| matches!(t, Exit | FakeBlueWall | RecessedWall) || (t == Dirt && block == Block::Dirt)
				|| !matches!(tile.object, Object::None | Object::RedKey | Object::BlueKey | Object::GreenKey | Object::YellowKey | Object::Bomb) {
				return false;
			}
			if tile.block == Block::None {
				self.land(pos, to, d);
				break;
			}
			if block != Block::Ice || tile.block != Block::Ice || to == start { return false }
			chain.push((pos, to));
			pos = to;
			origin = to;
		}
		for (pos, to) in chain.into_iter().rev() { self.land(pos, to, d); }
		true
	}

	fn land(&mut self, from: Pos, to: Pos, dir: Dir) {
		use Terrain::*;
		let block = mem::take(&mut self.s.tile_mut(from).block);
		if self.s.tiles[from].terrain == ReleasedTrap { self.s.tile_mut(from).terrain = Trap; }
		if self.s.player == to { self.dead = true; }
		let tile = self.s.tile_mut(to);
		tile.block = block;
		if tile.object == Object::Bomb {
			tile.object = Object::None;
			tile.block = Block::None;
		}
		match tile.terrain {
			Water | LilyPad => {
				tile.terrain = if block == Block::Ice { Ice } else { Dirt };
				tile.block = Block::None;
			}
			Fire if block == Block::Ice => {
				tile.terrain = Water;
				tile.block = Block::None;
			}
			Dirt if block == Block::Ice => tile.terrain = Floor,
			GreenButton => self.s.toggled ^= true,
			BrownButton => self.press(to),
			t if tile.block != Block::None && (t.ice() || t.force().is_some() || t == Teleport) => {
				self.moving.push_back((to, dir));
			}
			_ => {}
		}
	}

	fn settle_blocks(&mut self) -> Option<()> {
		while let Some((pos, dir)) = self.moving.pop_front() {
			if self.dead || self.action.slides > self.s.tiles.len() * 4 { return None }
			if self.s.tiles[pos].block == Block::None { continue }
			let t = self.s.tiles[pos].terrain;
			let moved = if t.ice() {
				self.move_block(pos, pos, t.slide(dir)) || self.move_block(pos, pos, dir.back())
			}
			else if let Some(d) = t.force() { self.move_block(pos, pos, d) }
			else if t == Terrain::Teleport { self.teleport(pos, dir, false) }
			else { false };
			if moved { self.action.slides += 1; }
		}
		Some(())
	}

	fn teleport(&mut self, src: Pos, dir: Dir, player: bool) -> bool {
		// The game searches backwards in reading order, including the source last.
		let mut dest = src;
		loop {
			dest = self.map.teleports[dest];
			if dest == src || !self.s.occupied(dest) {
				let moved = if player { self.move_player(dest, dir) } else { self.move_block(src, dest, dir) };
				if moved { return true }
			}
			if dest == src { return false }
		}
	}
}
