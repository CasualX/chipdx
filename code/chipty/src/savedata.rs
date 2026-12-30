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
	#[serde(default)]
	pub total_chips_collected: u64,
	#[serde(default)]
	pub total_deaths: u64,
	pub unlocked_levels: BTreeSet<String>,
	#[serde(default)]
	pub completed_levels: BTreeSet<String>,
	#[serde(default)]
	pub high_scores: HighScoresDto,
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
