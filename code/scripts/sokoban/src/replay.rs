use super::*;

// Give one input at the next movement boundary, then release it until Chip can move again.
// The engine selects the step duration (including fast tiles).
fn advance(game: &mut chipcore::GameState, input: chipcore::Input) {
	game.events.clear();
	game.tick(&input);
	while !game.is_game_over() {
		let player = game.ents.get(game.ps.master).unwrap();
		if game.time >= player.step_time + player.step_spd {
			break;
		}
		game.events.clear();
		game.tick(&chipcore::Input::NEUTRAL);
	}
}

pub fn verify(level: &chipty::LevelDto, board: &Board, placement: &[Pos], path: &[Dir]) -> Option<chipty::ReplayDto> {
	let mut game = chipcore::GameState::default();
	game.parse(level, chipcore::RngSeed::Manual(0));
	let mut state = board.start(placement);
	for &dir in path {
		let action = state.step(&board.map, dir)?;
		let input = match dir {
			Dir::N => chipcore::Input::UP,
			Dir::E => chipcore::Input::RIGHT,
			Dir::S => chipcore::Input::DOWN,
			Dir::W => chipcore::Input::LEFT,
		};
		advance(&mut game, input);
		for _ in 0..action.automatic {
			if game.is_game_over() {
				break;
			}
			advance(&mut game, chipcore::Input::NEUTRAL);
		}
		// Wait for sliding blocks on stable ground.
		// On a force floor the player must take the next decision immediately.
		if action.slides > 0 && !state.can_override {
			let ticks = game.ents.get(game.ps.master)?.base_spd as usize;
			for _ in 0..action.slides * ticks {
				if game.is_game_over() {
					break;
				}
				game.events.clear();
				game.tick(&chipcore::Input::NEUTRAL);
			}
		}
		if game.is_game_over() {
			break;
		}
		let p = game.ents.get(game.ps.master)?.pos;
		if p.y as usize * board.map.width + p.x as usize != state.player {
			return None;
		}
	}
	if game.game_over_reason() != Some(chipcore::GameOverReason::LevelComplete) {
		return None;
	}
	Some(game.save_replay(game.time as f32 / chipcore::FPS as f32))
}
