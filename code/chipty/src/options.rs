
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

#[derive(serde::Serialize, serde::Deserialize)]
#[derive(Clone, Debug)]
#[serde(default)]
pub struct OptionsDto {
	#[serde(skip_serializing_if = "Option::is_none")]
	pub last_levelset: Option<String>,
	pub background_music: bool,
	pub sound_effects: bool,
	// The music shortcut mutes without changing the volume.
	pub music_volume: u8,
	pub sound_volume: u8,
	pub developer_mode: bool,
	pub perspective: bool,
	pub zoom_mode: ZoomMode,
	pub environment_effects: bool,
	pub assist_mode: bool,
	pub step_mode: bool,
	pub auto_save_replay: bool,
	pub speedrun_mode: bool,
}

impl Default for OptionsDto {
	fn default() -> OptionsDto {
		OptionsDto {
			last_levelset: None,
			background_music: true,
			sound_effects: true,
			music_volume: u8::MAX,
			sound_volume: u8::MAX,
			developer_mode: false,
			perspective: true,
			zoom_mode: ZoomMode::default(),
			environment_effects: true,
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
