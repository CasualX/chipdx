use std::collections::{BTreeMap, BTreeSet};

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum LevelProgress {
	/// The level is not yet unlocked, hidden from the level select screen.
	#[default]
	Locked,
	/// The level is unlocked and can be played.
	Unlocked,
	/// The level is completed.
	Completed,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Clone, Debug, Default)]
pub struct SaveFileDto {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub current_level: Option<String>,
	pub unlocked_levels: BTreeSet<String>,
	#[serde(default)]
	pub completed_levels: BTreeSet<String>,
	#[serde(default)]
	pub high_scores: HighScoresDto,
	pub options: OptionsDto,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Clone, Debug, Default)]
pub struct HighScoresDto {
	#[serde(default)]
	pub ticks: BTreeMap<String, i32>,
	#[serde(default)]
	pub steps: BTreeMap<String, i32>,
	#[serde(default)]
	pub attempts: BTreeMap<String, i32>,
}

fn default_true() -> bool {
	true
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ZoomMode {
	#[default]
	Classic,
	Wide,
	Fit,
	Editor,
}

fn default_volume() -> u8 {
	u8::MAX
}

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Clone, Debug)]
pub struct OptionsDto {
	pub background_music: bool,
	pub sound_effects: bool,
	// Older saves only have the enable flags. The music shortcut mutes without changing the volume.
	#[serde(default = "default_volume")]
	pub music_volume: u8,
	#[serde(default = "default_volume")]
	pub sound_volume: u8,
	pub developer_mode: bool,
	#[serde(default = "default_true")]
	pub perspective: bool,
	#[serde(default)]
	pub zoom_mode: ZoomMode,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub environment_effects: Option<bool>,
	#[serde(default = "default_true")]
	pub assist_mode: bool,
	#[serde(default)]
	pub step_mode: bool,
	#[serde(default)]
	pub auto_save_replay: bool,
	#[serde(default)]
	pub speedrun_mode: bool,
}

impl Default for OptionsDto {
	fn default() -> OptionsDto {
		OptionsDto {
			background_music: true,
			sound_effects: true,
			music_volume: u8::MAX,
			sound_volume: u8::MAX,
			developer_mode: false,
			perspective: true,
			zoom_mode: ZoomMode::default(),
			environment_effects: None,
			assist_mode: true,
			step_mode: false,
			auto_save_replay: false,
			speedrun_mode: false,
		}
	}
}

impl OptionsDto {
	pub fn effective_music_volume(&self) -> u8 {
		if self.background_music { self.music_volume } else { 0 }
	}
	pub fn effective_sound_volume(&self) -> u8 {
		if self.sound_effects { self.sound_volume } else { 0 }
	}
	pub fn set_music_volume(&mut self, volume: u8) {
		self.background_music = volume != 0;
		self.music_volume = volume;
	}
	pub fn set_sound_volume(&mut self, volume: u8) {
		self.sound_effects = volume != 0;
		self.sound_volume = volume;
	}
}
