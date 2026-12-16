use chipcore::{GameEvent, GameOverReason, GameState, Input, RngSeed};
use chipty::{EntityKind, Terrain};
use cvmath::Vec2i;

fn level() -> GameState {
	let level = serde_json::from_str(include_str!("levels/lily_pad.json")).unwrap();
	let mut game = GameState::default();
	game.parse(&level, RngSeed::Manual(0));
	game
}

fn step(game: &mut GameState, input: Input) {
	let ticks = game.ents.get(game.ps.master).unwrap().base_spd;
	for _ in 0..ticks {
		game.tick(&input);
	}
}

#[test]
fn pad_sinks_only_after_a_successful_step_off() {
	let mut game = level();
	let pad = Vec2i(5, 8);
	step(&mut game, Input::DOWN);
	step(&mut game, Input::DOWN);
	step(&mut game, Input::NEUTRAL);
	step(&mut game, Input::LEFT);
	assert_eq!(game.ents.get(game.ps.master).unwrap().pos, pad);
	assert_eq!(game.field.get_terrain(pad), Terrain::LilyPad);

	step(&mut game, Input::DOWN);
	assert_eq!(game.field.get_terrain(pad), Terrain::Water);
	assert_eq!(game.field.get_terrain(Vec2i(5, 9)), Terrain::LilyPad);
	step(&mut game, Input::UP);
	assert!(game.events.take().contains(&GameEvent::GameOver { reason: GameOverReason::Drowned }));
}

#[test]
fn blocks_sink_on_entry() {
	for (input, x, result) in [(Input::LEFT, 2, Terrain::Dirt), (Input::RIGHT, 8, Terrain::Ice)] {
		let mut game = level();
		let pad = Vec2i(x, 6);
		step(&mut game, input);
		assert_eq!(game.field.get_terrain(pad), Terrain::LilyPad);
		step(&mut game, input);
		assert_eq!(game.field.get_terrain(pad), result);
		assert_eq!(game.qt.count_at(pad), 0);
		assert!(game.events.take().contains(&GameEvent::WaterSplash { pos: pad }));
	}
}

#[test]
fn pads_under_a_tank_ball_glider_and_fireball() {
	let mut game = level();
	// Creatures wait one step, then advance two tiles onto the pads.
	for _ in 0..3 {
		step(&mut game, Input::NEUTRAL);
	}
	assert_eq!(game.field.get_terrain(Vec2i(3, 2)), Terrain::Water);
	assert!(!game.ents.iter().any(|e| e.kind == EntityKind::Tank));
	for x in [5, 7, 9] {
		assert_eq!(game.field.get_terrain(Vec2i(x, 2)), Terrain::LilyPad);
		assert_eq!(game.qt.count_at(Vec2i(x, 2)), 1);
	}

	step(&mut game, Input::NEUTRAL);
	assert_eq!(game.field.get_terrain(Vec2i(5, 2)), Terrain::Water);
	assert_eq!(game.qt.count_at(Vec2i(5, 1)), 1);
	for x in [7, 9] {
		assert_eq!(game.field.get_terrain(Vec2i(x, 2)), Terrain::LilyPad);
		assert_eq!(game.qt.count_at(Vec2i(x, 1)), 1);
	}
}
