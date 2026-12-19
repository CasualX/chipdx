
#[derive(Clone, Debug, PartialEq)]
pub enum PlayEvent {
	PlaySound { sound: chipty::SoundFx, volume: f32 },
	PlayMusic { music: Option<chipty::MusicId>, volume: f32 },
	SetTitle,
	Restart,
	Quit,
}
