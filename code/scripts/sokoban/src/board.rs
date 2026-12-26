//! Conversion between the level file format and the independent simulator.
use super::*;

pub struct Board {
	pub map: Map,
	pub initial: State,
	pub floor: Vec<Pos>,
	pub bridge: Option<Bridge>,
}

fn terrain(t: chipty::Terrain) -> Result<Terrain, String> {
	use chipty::Terrain as T;
	use Terrain::*;
	Ok(match t {
		T::Blank | T::Floor | T::DirtBlock | T::Hint | T::FakeExit | T::BlueButton => Floor,
		T::Wall | T::CloneMachine | T::InvisibleWall | T::HiddenWall | T::RealBlueWall | T::WaterHazard | T::Socket => Wall,
		T::RedLock => DoorRed, T::BlueLock => DoorBlue, T::GreenLock => DoorGreen, T::YellowLock => DoorYellow,
		T::Exit => Exit, T::Water => Water, T::LilyPad => LilyPad, T::Fire => Fire, T::Gravel => Gravel, T::Dirt => Dirt,
		T::FakeBlueWall => FakeBlueWall, T::RecessedWall => RecessedWall,
		T::GreenButton => GreenButton, T::BrownButton => BrownButton, T::BearTrap => Trap, T::Teleport => Teleport,
		T::ToggleWall => ToggleWall, T::ToggleFloor => ToggleFloor,
		T::Ice => Ice, T::IceNE => IceNE, T::IceNW => IceNW, T::IceSE => IceSE, T::IceSW => IceSW,
		T::ForceN => ForceN, T::ForceE => ForceE, T::ForceS => ForceS, T::ForceW => ForceW,
		T::ThinWallN => ThinWallN, T::ThinWallE => ThinWallE, T::ThinWallS => ThinWallS, T::ThinWallW => ThinWallW,
		T::ThinWallNE => ThinWallNE, T::ThinWallNW => ThinWallNW, T::ThinWallSE => ThinWallSE, T::ThinWallSW => ThinWallSW,
		T::ThinWallH => ThinWallH, T::ThinWallV => ThinWallV,
		_ => return Err(format!("Unsupported terrain {t:?}")),
	})
}

fn object(kind: chipty::EntityKind) -> Result<Object, String> {
	use chipty::EntityKind as E;
	use Object::*;
	Ok(match kind {
		E::Chip => Chip, E::Socket => Socket, E::Bomb => Bomb, E::Thief => Thief,
		E::RedKey => RedKey, E::BlueKey => BlueKey, E::GreenKey => GreenKey, E::YellowKey => YellowKey,
		E::Flippers => Flippers, E::FireBoots => FireBoots, E::IceSkates => IceSkates, E::SuctionBoots => SuctionBoots,
		_ => return Err(format!("Unsupported entity {kind:?}")),
	})
}

impl Board {
	pub fn parse(level: &chipty::LevelDto) -> Result<Self, String> {
		let field = &level.map;
		if !(3..=255).contains(&field.width) || !(3..=255).contains(&field.height)
			|| field.data.len() != (field.width * field.height) as usize {
			return Err("Invalid map size or data length".into());
		}
		let mut map = Map {
			width: field.width as usize, height: field.height as usize,
			required_chips: level.required_chips.try_into().map_err(|_| "Invalid chip count")?,
			traps: Vec::new(), teleports: vec![0; field.data.len()],
		};
		let index = |v: Vec2i| {
			if v.x < 0 || v.y < 0 || v.x >= field.width || v.y >= field.height {
				Err(format!("Position outside map: {v:?}"))
			}
			else { Ok((v.y * field.width + v.x) as usize) }
		};
		let mut tiles = Vec::new();
		let mut floor = Vec::new();
		let mut ports = Vec::new();
		for (p, &id) in field.data.iter().enumerate() {
			let &raw = field.legend.get(id as usize).ok_or("Invalid terrain index")?;
			if raw == chipty::Terrain::Floor { floor.push(p); }
			if raw == chipty::Terrain::Teleport { ports.push(p); }
			let block = if raw == chipty::Terrain::DirtBlock { Block::Dirt } else { Block::None };
			tiles.push(Tile { terrain: terrain(raw)?, block, object: Object::None });
		}
		for (i, &p) in ports.iter().enumerate() {
			map.teleports[p] = ports[(i + ports.len() - 1) % ports.len()];
		}
		for conn in &level.connections {
			let (src, dest) = (index(conn.src)?, index(conn.dest)?);
			if tiles[src].terrain != Terrain::BrownButton || tiles[dest].terrain != Terrain::Trap {
				return Err("Only brown button to bear trap connections are supported".into());
			}
			map.traps.push((src, dest));
		}
		let mut player = None;
		for ent in &level.entities {
			let p = index(ent.pos)?;
			let tile = &mut tiles[p];
			// Blocks can be flicked out of solid tiles. Cloner contents are templates.
			if tile.terrain == Terrain::Wall && (!matches!(ent.kind, chipty::EntityKind::Block | chipty::EntityKind::IceBlock)
				|| field.legend[field.data[p] as usize] == chipty::Terrain::CloneMachine) {
				return Err(format!("Unsupported entity in a wall or cloner at {:?}", ent.pos));
			}
			match ent.kind {
				chipty::EntityKind::Player => {
					if player.replace(p).is_some() { return Err("Multiple players".into()) }
				}
				chipty::EntityKind::Block | chipty::EntityKind::IceBlock => {
					if tile.block != Block::None { return Err("Overlapping blocks".into()) }
					if tile.terrain.force().is_some() || (ent.face_dir.is_some() && (tile.terrain.ice() || matches!(tile.terrain, Terrain::Trap | Terrain::Teleport))) {
						return Err("Initially moving blocks are unsupported".into());
					}
					tile.block = if ent.kind == chipty::EntityKind::IceBlock { Block::Ice } else { Block::Dirt };
				}
				kind => {
					if tile.object != Object::None { return Err("Overlapping objects".into()) }
					tile.object = object(kind)?;
					if tile.terrain.force().is_some() && !matches!(tile.object, Object::Socket | Object::Thief) {
						return Err("Independently moving objects on force floors are unsupported".into());
					}
				}
			}
		}
		let player = player.ok_or("Missing player")?;
		if !tiles.iter().any(|t| t.terrain == Terrain::Exit) { return Err("Missing exit".into()) }
		if tiles[player].block != Block::None || tiles[player].object != Object::None {
			return Err("Player must start on an unoccupied tile".into());
		}
		floor.retain(|&p| p != player && tiles[p].block == Block::None && tiles[p].object == Object::None);
		let initial = State::new(tiles, player);
		let bridge = Bridge::new(&map, &initial);
		Ok(Board { map, initial, floor, bridge })
	}

	pub fn start(&self, placement: &[Pos]) -> State {
		let mut state = self.initial.clone();
		for &p in placement { state.tile_mut(p).block = Block::Dirt; }
		state
	}

	pub fn place(&self, level: &mut chipty::LevelDto, placement: &[Pos]) {
		for &p in placement {
			let pos = Vec2i((p % self.map.width) as i32, (p / self.map.width) as i32);
			level.entities.push(chipty::EntityArgs { kind: chipty::EntityKind::Block, pos, face_dir: None, step_offset: 0 });
		}
		// The search is untimed and sorting entities can invalidate camera targets.
		level.time_limit = 0;
		level.camera_triggers.clear();
		level.normalize();
		level.replays = None;
		level.trophies = None;
	}
}
