use super::*;

const OPTIONS_PATH: &str = "save/options.json";

pub fn load_options() -> chipty::OptionsDto {
	read_file(path::Path::new(OPTIONS_PATH)).ok()
		.and_then(|content| serde_json::from_str(&content).ok())
		.unwrap_or_default()
}

#[derive(Default)]
pub struct PlayState {
	frame_clock: FrameClock,
	pub fx: Option<Box<fx::FxState>>,
	pub warp: Option<Box<fx::FxState>>,
	pub menu: menu::MenuState,
	pub events: Vec<PlayEvent>,
	pub lvsets: LevelSets,
	pub save_data: SaveData,
	pub options: chipty::OptionsDto,
	pub metrics: shade::DrawMetrics,
	pub single_level_session: bool,
	pub auto_play_embedded_replay: bool,
}

impl Drop for PlayState {
	fn drop(&mut self) {
		self.flush_save();
	}
}

impl cvar::IVisit for PlayState {
	fn visit(&mut self, f: &mut dyn FnMut(&mut dyn cvar::INode)) {
		if let Some(fx) = &mut self.fx {
			fx.visit(f);
		}
	}
}

impl PlayState {
	pub fn new(config: &crate::config::Config) -> PlayState {
		let mut play = PlayState::default();
		play.options = load_options();
		play.auto_play_embedded_replay = config.auto_play_embedded_replay;
		play
	}

	fn flush_save(&mut self) {
		if !self.save_data.dirty {
			return;
		}
		let Some(set) = self.lvsets.collection.get(self.lvsets.selected as usize) else {
			return;
		};
		self.save_data.save(set);
	}

	fn save_options(&self) {
		let content = serde_json::to_string_pretty(&self.options).unwrap();
		if let Err(err) = write_file(path::Path::new(OPTIONS_PATH), &content) {
			eprintln!("Error saving {OPTIONS_PATH}: {err}");
		}
	}

	pub fn load_single_level(&mut self, level_set: LevelSet) {
		self.flush_save();
		self.single_level_session = true;
		self.fx = None;
		self.warp = None;
		self.menu.close_all();
		self.lvsets.selected = 0;
		self.lvsets.collection.clear();
		self.lvsets.collection.push(level_set);
		self.save_data.load(self.lvsets.current());
	}

	pub fn remember_levelset(&mut self, index: usize) {
		let name = &self.lvsets.collection[index].name;
		if self.options.last_levelset.as_ref() != Some(name) {
			self.options.last_levelset = Some(name.clone());
			self.save_options();
		}
	}

	fn levelset_menu_index(&self) -> usize {
		if self.lvsets.selected >= 0 {
			return self.lvsets.selected as usize;
		}
		self.options.last_levelset.as_ref()
			.and_then(|name| self.lvsets.collection.iter().position(|set| &set.name == name))
			.unwrap_or(0)
	}

	pub fn launch(&mut self, g: &mut dyn shade::IGraphics) {
		self.flush_save();
		if self.lvsets.collection.is_empty() {
			return;
		}
		let mut splash = Vec::new();
		for level_set in &self.lvsets.collection {
			let Some(data) = &level_set.splash
			else {
				splash.push(None);
				continue
			};
			let props = shade::TextureProps::default();
			if let Ok(animated_image) = shade::image::AnimatedImage::load_memory(data) {
				let animated_texture = g.animated_image(&animated_image, &props);
				splash.push(Some(animated_texture));
			}
		}
		self.menu.stack.push(menu::Menu::LevelSet(menu::LevelSetMenu::new(
			self.levelset_menu_index(),
			self.lvsets.collection.iter().map(|level_set| level_set.title.clone()).collect(),
			splash,
		)));
		// The menu owns the cursor. No save is active until confirmation.
		self.lvsets.selected = -1;
	}

	pub fn think(&mut self, input: &chipcore::Input) {
		let menu_active = self.menu.think(input);

		if let Some(fx) = &mut self.fx {
			// Warps replace the game state in sync(), outside this tick.
			let before = fx.game.ps.chips;
			fx.think(input, menu_active);
			if !fx.is_preview && fx.replay_inputs.is_none() && fx.game.ps.chips > before {
				self.save_data.chips_collected(fx.game.ps.chips - before);
			}
		}

		self.sync();
	}

	pub fn play_level(&mut self, level_number: i32) {
		// Restart a segmented run with the player's own inputs first.
		if let Some(fx) = self.fx.as_ref().filter(|fx| self.save_data.segmented_speedrun && fx.level_number == level_number) {
			self.start_level(level_number, chipcore::RngSeed::Manual(fx.game.field.seed), Some(fx.game.inputs.clone()));
			return;
		}
		if self.auto_play_embedded_replay {
			if let Some((seed, inputs)) = self.embedded_replay(level_number, 0) {
				self.start_level(level_number, chipcore::RngSeed::Manual(seed), Some(inputs));
				return;
			}
		}
		self.start_level(level_number, chipcore::RngSeed::System, None);
	}

	fn embedded_replay(&self, level_number: i32, index: usize) -> Option<(u64, Vec<u8>)> {
		let level = self.lvsets.current().levels.get((level_number - 1) as usize)?;
		let replay = level.replays.as_ref()?.get(index)?;
		let seed = u64::from_str_radix(&replay.seed, 16).ok()?;
		let inputs = chipty::try_decode(&replay.inputs)?;
		Some((seed, inputs))
	}

	pub fn play_replay(&mut self, level_number: i32, replay_index: Option<usize>) {
		if let Some((seed, inputs)) = replay_index.and_then(|i| self.embedded_replay(level_number, i)) {
			self.start_level(level_number, chipcore::RngSeed::Manual(seed), Some(inputs));
		}
		else {
			self.play_level(level_number);
		}
	}

	fn start_level(&mut self, level_number: i32, seed: chipcore::RngSeed, inputs: Option<Vec<u8>>) {
		// If loading a level fails just... do nothing
		let Some(level) = self.lvsets.current().levels.get((level_number - 1) as usize)
		else { return };

		// Update save data
		self.save_data.current_level = level_number;
		let attempts = self.save_data.increase_level_attempts();
		self.save_data.save(&self.lvsets.current());

		// Create the FX state
		let mut fx = fx::FxState::new(level_number, level, seed, tiles::tile_gfx);
		fx.game.ps.attempts = attempts;
		fx.replay_inputs = inputs;
		apply_fx_options(&mut fx, &self.options);
		self.fx = Some(fx);
		self.warp = None;

		self.menu.close_all();
		self.events.push(PlayEvent::SetTitle);
		self.play_music();
	}

	fn preview_level(&mut self, level_number: i32) {
		self.fx = if let Some(level) = self.lvsets.current().levels.get((level_number - 1) as usize) {
			let mut fx = fx::FxState::new(level_number, level, chipcore::RngSeed::System, tiles::tile_gfx);
			fx.is_preview = true;
			apply_fx_options(&mut fx, &self.options);
			Some(fx)
		}
		else {
			None
		};
		self.warp = None;
	}

	pub fn toggle_music(&mut self) {
		let options = &mut self.options;
		options.background_music = options.effective_music_volume() == 0;
		if options.music_volume == 0 {
			options.music_volume = u8::MAX;
		}
		if let Some(menu::Menu::Options(menu)) = self.menu.stack.last_mut() {
			menu.options.background_music = options.background_music;
			menu.options.music_volume = options.music_volume;
		}
		self.save_options();
		self.play_music();
	}

	fn play_sound(&mut self, sound: chipty::SoundFx) {
		let volume = self.options.effective_sound_volume();
		if volume > 0 {
			let volume = volume as f32 / u8::MAX as f32;
			self.events.push(PlayEvent::PlaySound { sound, volume });
		}
	}

	fn play_music(&mut self) {
		let volume = self.options.effective_music_volume();
		let music = if volume == 0 {
			None
		}
		else if let Some(fx) = &self.fx {
			if fx.is_preview {
				Some(chipty::MusicId::MenuMusic)
			}
			else {
				Some(chipty::MusicId::GameMusic)
			}
		}
		else {
			Some(chipty::MusicId::MenuMusic)
		};
		let volume = 0.375 * volume as f32 / u8::MAX as f32;
		self.events.push(PlayEvent::PlayMusic { music, volume });
	}

	pub fn sync(&mut self) {
		let events = mem::replace(&mut self.menu.events, Vec::new());
		for evt in events {
			// eprintln!("MenuEvent: {:?}", evt);
			match evt {
				menu::MenuEvent::LoadLevelSet { index } => {
					self.flush_save();
					self.events.push(PlayEvent::SetTitle);
					self.lvsets.selected = index as i32;
					self.remember_levelset(index);
					let level_set = self.lvsets.current();
					self.save_data.load(level_set);
					self.save_data.save(level_set);
					self.menu.open_main(self.save_data.current_level > 0, &level_set.title);
					self.play_music();
				}
				menu::MenuEvent::NewGame => {
					self.play_level(1);
				}
				menu::MenuEvent::OpenMainMenu => {
					if self.single_level_session {
						continue;
					}
					self.flush_save();
					self.fx = None;
					self.events.push(PlayEvent::SetTitle);
					self.menu.open_main(self.save_data.current_level > 0, &self.lvsets.current().title);
					self.play_music();
				}
				menu::MenuEvent::SwitchLevelSet => {
					if self.single_level_session {
						continue;
					}
					self.fx = None;
					self.menu.close_all();
					self.events.push(PlayEvent::Restart);
					self.events.push(PlayEvent::SetTitle);
				}
				menu::MenuEvent::PreviewLevel { level_number } => {
					self.preview_level(level_number);
				}
				menu::MenuEvent::OpenGoToLevel => {
					// Start previewing at the current level
					if self.save_data.get_level_progress(self.save_data.current_level).is_some() {
						self.preview_level(self.save_data.current_level);
					}

					let mut menu = menu::GoToLevel::default();
					menu.load_items(&self.lvsets.current(), &self.save_data);
					self.menu.stack.push(menu::Menu::GoToLevel(menu));
				}
				menu::MenuEvent::OpenUnlockLevel => {
					let menu = menu::UnlockLevelMenu {
						selected: 0,
						password: [None; 4],
					};
					self.menu.stack.push(menu::Menu::UnlockLevel(menu));
				}
				menu::MenuEvent::EnterPassword { code } => {
					// Secret code to soft-unlock all levels
					if code == *b"CHIP" {
						self.save_data.show_hidden_levels ^= true;
						self.menu.open_main(true, &self.lvsets.current().title);
						return;
					}
					let mut success = false;
					for (index, level) in self.lvsets.current().levels.iter().enumerate() {
						if let Some(level_password) = &level.password {
							if level_password.as_bytes() == code.as_slice() {
								let level_number = index as i32 + 1;
								self.save_data.unlock_level(level_number);
								success = true;
							}
						}
					}
					if success {
						self.menu.open_main(true, &self.lvsets.current().title);
					}
				}
				menu::MenuEvent::PlayLevel { level_number } => {
					self.play_level(level_number);
				}
				menu::MenuEvent::PlayNextLevel => {
					let level_number = if let Some(fx) = &self.fx { fx.level_number + 1 } else { 1 };
					self.play_level(level_number);
				}
				menu::MenuEvent::RetryLevel | menu::MenuEvent::RestartLevel => {
					let level_number = if let Some(fx) = &self.fx { fx.level_number } else { 1 };
					self.play_level(level_number);
				}
				menu::MenuEvent::Continue => {
					let level_number = i32::max(1, self.save_data.current_level);
					self.play_level(level_number);
				}
				menu::MenuEvent::ResumePlay => {
					if let Some(fx) = &mut self.fx {
						self.menu.close_all();
						fx.resume();
					}
				}
				menu::MenuEvent::SaveReplay => {
					if let Some(fx) = &self.fx {
						save_replay(self.lvsets.current(), fx);
					}
				}
				menu::MenuEvent::OpenAbout => {
					if let Some(about) = &self.lvsets.current().about {
						let menu = menu::AboutMenu {
							text: about.clone(),
						};
						self.menu.stack.push(menu::Menu::About(menu));
					}
				}
				menu::MenuEvent::ExitGame => {
					if self.single_level_session {
						continue;
					}
					self.menu.close_all();
					self.fx = None;
					self.events.push(PlayEvent::Quit);
				}
				menu::MenuEvent::OpenOptions => {
					let menu = menu::OptionsMenu {
						selected: 0,
						options: self.options.clone(),
					};
					self.menu.stack.push(menu::Menu::Options(menu));
				}
				menu::MenuEvent::OpenPauseMenu => {
					if let Some(fx) = &mut self.fx {
						fx.pause();
					}
				}
				menu::MenuEvent::OpenScoutMode => {
					if let Some(fx) = &mut self.fx {
						fx.scout();
					}
				}
				menu::MenuEvent::SetMusicVolume { value } => {
					if self.options.effective_music_volume() != value {
						self.options.set_music_volume(value);
						self.save_options();
						self.play_music();
					}
				}
				menu::MenuEvent::SetSoundVolume { value } => {
					if self.options.effective_sound_volume() != value {
						self.options.set_sound_volume(value);
						self.save_options();
					}
				}
				menu::MenuEvent::SetDeveloperMode { value } => {
					if self.options.developer_mode != value {
						self.options.developer_mode = value;
						self.save_options();
					}
				}
				menu::MenuEvent::SetPerspective { value } => {
					if self.options.perspective != value {
						self.options.perspective = value;
						self.save_options();
						if let Some(fx) = &mut self.fx {
							fx.camera.set_perspective(value);
						}
					}
				}
				menu::MenuEvent::SetZoomMode { value } => {
					if self.options.zoom_mode != value {
						self.options.zoom_mode = value;
						self.save_options();
						if let Some(fx) = &mut self.fx {
							fx.camera.set_zoom_mode(value, true, fx.time);
						}
					}
				}
				menu::MenuEvent::SetEnvironmentEffects { value } => {
					if self.options.environment_effects != value {
						self.options.environment_effects = value;
						self.save_options();
						if let Some(fx) = &mut self.fx {
							fx.environment_effects = value;
						}
					}
				}
				menu::MenuEvent::SetAssistMode { value } => {
					if self.options.assist_mode != value {
						self.options.assist_mode = value;
						self.save_options();
						if let Some(fx) = &mut self.fx {
							fx.set_assist_mode(value);
						}
					}
				}
				menu::MenuEvent::SetStepMode { value } => {
					if self.options.step_mode != value {
						self.options.step_mode = value;
						self.save_options();
						if let Some(fx) = &mut self.fx {
							fx.step_mode = value;
						}
					}
				}
				menu::MenuEvent::SetAutoSaveReplay { value } => {
					if self.options.auto_save_replay != value {
						self.options.auto_save_replay = value;
						self.save_options();
					}
				}
				menu::MenuEvent::SetSpeedrunMode { value } => {
					if self.options.speedrun_mode != value {
						self.options.speedrun_mode = value;
						self.save_options();
					}
				}
				menu::MenuEvent::CursorMove => self.play_sound(chipty::SoundFx::CursorMove),
				menu::MenuEvent::CursorSelect => self.play_sound(chipty::SoundFx::CursorSelect),
				menu::MenuEvent::CloseMenu => {
					self.menu.close_menu(self.fx.is_some());
				}
				menu::MenuEvent::PreviewExit => {
					self.fx = None;
				}
				menu::MenuEvent::SaveState => {
					if let Some(fx) = &mut self.fx {
						fx.warps_set += 1;
						self.warp = Some(fx.clone());
					}
				}
				menu::MenuEvent::LoadState => {
					if let Some(warp) = &mut self.warp {
						// Update progression state
						warp.warps_used += 1;
						warp.game.ps.attempts = self.save_data.increase_level_attempts();

						// Restore the animation clock while keeping the run timer going.
						let mut warp = warp.clone();
						if let Some(current) = &self.fx {
							warp.game_elapsed = current.game_elapsed;
						}
						warp.resume();

						// Resume restores the player controller. Apply the current view and
						// refresh assist fades before the first frame at the warp point.
						apply_fx_options(&mut warp, &self.options);
						warp.camera.snap_perspective();

						// Step mode already waits for user input
						if !warp.step_mode {
							warp.game.time_state = chipcore::TimeState::Waiting;
						}

						self.fx = Some(warp);
					}
				}
			}
		}

		if let Some(fx) = &mut self.fx {
			let events = mem::replace(&mut fx.events, Vec::new());
			for evt in events {
				// eprintln!("FxEvent: {:?}", evt);
				match evt {
					fx::FxEvent::PlaySound(sound) => self.play_sound(sound),
					fx::FxEvent::ScoutMode => play_fx_scout(self),
					fx::FxEvent::PauseGame => play_fx_pause(self),
					fx::FxEvent::ResumePlay => play_fx_unpause(self),
					fx::FxEvent::LevelComplete => play_fx_level_complete(self),
					fx::FxEvent::GameOver => play_fx_game_over(self),
					// _ => {}
				}
			}
		}
	}

	pub fn draw(&mut self, g: &mut dyn shade::IGraphics, resx: &fx::Resources, time: f64) {
		let dt = self.frame_clock.advance(time);
		let menu_open = !self.menu.stack.is_empty();
		if let Some(fx) = &mut self.fx {
			fx.hud_enabled = !menu_open;
			fx.draw(g, resx, dt);
			if !menu_open && !self.options.developer_mode && !self.options.speedrun_mode {
				return;
			}
		}

		let mut pass = g.begin(&shade::BeginArgs {
			viewport: resx.viewport,
			color: &[resx.color()],
			..Default::default()
		});
		if self.fx.is_none() {
			render::draw_background(&mut pass, resx);
		}
		else if menu_open {
			menu::darken(&mut pass, resx, 168);
		}
		self.menu.draw(&mut pass, resx, time);

		if self.options.developer_mode {
			menu::draw_metrics(&mut pass, resx, &self.metrics, self.fx.is_some().then_some(dt));
		}

		if let Some(fx) = &self.fx {
			if !fx.is_preview && self.options.speedrun_mode {
				let realtime = if fx.game.is_game_over() { fx.game_realtime }
				else { fx.game_elapsed as f32 };

				let step_offset = if let Some(player) = fx.game.ents.get(fx.game.ps.master) {
					player.step_time % player.base_spd
				}
				else { 0 };

				menu::PlayMetrics {
					level_number: fx.level_number,
					level_name: &fx.game.field.name,
					attempts: fx.game.ps.attempts,
					time: fx.game.time,
					realtime,
					step_offset,
					steps: fx.game.ps.steps,
					bonks: fx.game.ps.bonks,
				}.draw(&mut pass, resx);
			}
		}
	}
}

fn apply_fx_options(fx: &mut fx::FxState, options: &chipty::OptionsDto) {
	fx.step_mode = options.step_mode;
	fx.set_assist_mode(options.assist_mode);
	fx.environment_effects = options.environment_effects;
	fx.camera.set_perspective(options.perspective);
	fx.camera.set_zoom_mode(options.zoom_mode, false, fx.time);
}

fn play_fx_scout(this: &mut PlayState) {
	let Some(_fx) = &mut this.fx else {
		return
	};

	let menu = menu::ScoutMode::default();
	this.menu.stack.push(menu::Menu::Scout(menu));
}

fn play_fx_pause(this: &mut PlayState) {
	let Some(fx) = &this.fx else {
		return
	};

	let menu = menu::PauseMenu {
		selected: 0,
		assist_mode: this.options.assist_mode,
		has_warp: this.warp.is_some(),
		level_number: fx.level_number,
		level_name: fx.game.field.name.clone(),
	};
	this.menu.stack.push(menu::Menu::Pause(menu));
}

fn play_fx_unpause(this: &mut PlayState) {
	this.menu.close_all();
}

fn play_fx_level_complete(this: &mut PlayState) {
	let Some(fx) = &this.fx else {
		return
	};

	// Check for high scores
	let scores = savedata::Scores {
		ticks: fx.game.time,
		steps: fx.game.ps.steps,
	};
	let time_high_score = this.save_data.get_time_high_score(fx.level_number);
	let steps_high_score = this.save_data.get_steps_high_score(fx.level_number);
	let high_score =
		(time_high_score < 0 || scores.ticks < time_high_score) ||
		(steps_high_score < 0 || scores.steps < steps_high_score);
	// Update save data
	this.save_data.complete_level(fx.level_number, Some(scores));
	this.save_data.save(&this.lvsets.current());

	// Auto-save replay if enabled or if a new high score was achieved
	if this.options.auto_save_replay || high_score {
		save_replay(this.lvsets.current(), fx);
	}

	// Show game win menu
	let menu = menu::GameWinMenu {
		selected: 0,
		level_number: fx.level_number,
		level_name: fx.game.field.name.clone(),
		attempts: fx.game.ps.attempts,
		time: fx.game.time,
		steps: fx.game.ps.steps,
		bonks: fx.game.ps.bonks,
		time_high_score,
		steps_high_score,
		..Default::default()
	};
	if high_score {
		this.play_sound(chipty::SoundFx::GameWin);
	}
	this.menu.stack.push(menu::Menu::GameWin(menu));
}

fn play_fx_game_over(this: &mut PlayState) {
	let Some(fx) = &this.fx else {
		return
	};

	if !fx.is_preview && fx.replay_inputs.is_none() {
		this.save_data.record_death();
		this.save_data.save(this.lvsets.current());
	}

	let menu = menu::GameOverMenu {
		selected: 0,
		reason: fx.game.game_over_reason(),
		has_warp: this.warp.is_some(),
		level_number: fx.level_number,
		level_name: fx.game.field.name.clone(),
		attempts: fx.game.ps.attempts,
		time: fx.game.time,
		steps: fx.game.ps.steps,
		bonks: fx.game.ps.bonks,
	};
	this.menu.stack.push(menu::Menu::GameOver(menu));
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn save_replay(lvset: &LevelSet, fx: &fx::FxState) {
	let replay = fx.game.save_replay(fx.game_realtime);
	let replay = chipty::ReplayDto {
		warps_set: fx.warps_set,
		warps_used: fx.warps_used,
		unpauses: fx.unpauses,
		..replay
	};
	let record = serde_json::to_string_pretty(&replay).unwrap();
	let path = format!("save/{}/replay/level{}.attempt{}.json", lvset.name, fx.level_number, fx.game.ps.attempts);
	if let Err(err) = write_file(&path::Path::new(&path), &record) {
		eprintln!("Error saving replay: {}", err);
	}
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn save_replay(_lvset: &LevelSet, _fx: &fx::FxState) {}
