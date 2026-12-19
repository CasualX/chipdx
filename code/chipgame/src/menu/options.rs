use super::*;

#[derive(Default)]
pub struct OptionsMenu {
	pub selected: u8,
	pub options: chipty::OptionsDto,
	pub environment_effects: bool,
}

const VOLUME_LEVELS: u8 = 5;
const VOLUME_STEP: u8 = u8::MAX / VOLUME_LEVELS;

// Round to the nearest displayed level, reserving Off for silence.
fn volume_level(volume: u8) -> u8 {
	if volume == 0 { 0 } else { (volume.saturating_add(VOLUME_STEP / 2) / VOLUME_STEP).max(1) }
}

const ZOOM_MODES: [chipty::ZoomMode; 3] = [
	chipty::ZoomMode::Classic,
	chipty::ZoomMode::Wide,
	chipty::ZoomMode::Fit,
];

enum Setting<'a> {
	Music(u8),
	Sound(u8),
	Toggle(&'a mut bool, fn(bool) -> MenuEvent),
	Zoom(&'a mut chipty::ZoomMode),
	Back,
}

impl Setting<'_> {
	// The same bounds drive both input and the direction indicators.
	fn position(&self) -> (u8, u8) {
		match self {
			Self::Music(level) | Self::Sound(level) => (*level, VOLUME_LEVELS),
			Self::Toggle(value, _) => (u8::from(**value), 1),
			Self::Zoom(mode) => match ZOOM_MODES.iter().position(|m| m == *mode) {
				Some(index) => (index as u8, ZOOM_MODES.len() as u8 - 1),
				None => (0, 0), // Editor zoom is fixed.
			},
			Self::Back => (0, 0),
		}
	}

	fn text(&self) -> &'static str {
		match self {
			Self::Music(level) | Self::Sound(level) => [
				"\x1b[color=#f66]Off", "\x1b[color=#0f8]1/5", "\x1b[color=#0f8]2/5",
				"\x1b[color=#0f8]3/5", "\x1b[color=#0f8]4/5", "\x1b[color=#0f8]5/5",
			][*level as usize],
			Self::Toggle(value, _) => if **value { "\x1b[color=#0f0]On" } else { "\x1b[color=#f66]Off" },
			Self::Zoom(mode) => match **mode {
				chipty::ZoomMode::Classic => "\x1b[color=#0f0]Classic",
				chipty::ZoomMode::Wide => "\x1b[color=#ff0]Wide",
				chipty::ZoomMode::Fit => "\x1b[color=#0ff]Fit",
				chipty::ZoomMode::Editor => "\x1b[color=#0ff]Editor",
			},
			Self::Back => "",
		}
	}
}

impl OptionsMenu {
	fn items(&mut self) -> [(&'static str, Setting<'_>); 10] {
		use Setting::*;
		let options = &mut self.options;
		[
			("Background music", Music(volume_level(options.effective_music_volume()))),
			("Sound effects", Sound(volume_level(options.effective_sound_volume()))),
			("Perspective", Toggle(&mut options.perspective, |value| MenuEvent::SetPerspective { value })),
			("Camera zoom", Zoom(&mut options.zoom_mode)),
			("Environment effects", Toggle(&mut self.environment_effects, |value| MenuEvent::SetEnvironmentEffects { value })),
			("Assist mode", Toggle(&mut options.assist_mode, |value| MenuEvent::SetAssistMode { value })),
			("Step mode", Toggle(&mut options.step_mode, |value| MenuEvent::SetStepMode { value })),
			("Speedrun mode", Toggle(&mut options.speedrun_mode, |value| MenuEvent::SetSpeedrunMode { value })),
			("Developer mode", Toggle(&mut options.developer_mode, |value| MenuEvent::SetDeveloperMode { value })),
			("Back", Back),
		]
	}

	fn change(&mut self, input: &Input) -> Option<MenuEvent> {
		let index = self.selected as usize;
		let (_, setting) = self.items().into_iter().nth(index)?;
		let (current, max) = setting.position();
		let value = match (input.left.is_pressed(), input.right.is_pressed()) {
			(true, false) if current > 0 => current - 1,
			(false, true) if current < max => current + 1,
			(false, false) if input.a.is_pressed() => match setting {
				Setting::Toggle(..) => 1 - current,
				Setting::Back => return Some(MenuEvent::CloseMenu),
				_ => return None,
			},
			_ => return None,
		};
		Some(match setting {
			Setting::Music(_) => {
				let value = value * VOLUME_STEP;
				self.options.set_music_volume(value);
				MenuEvent::SetMusicVolume { value }
			}
			Setting::Sound(_) => {
				let value = value * VOLUME_STEP;
				self.options.set_sound_volume(value);
				MenuEvent::SetSoundVolume { value }
			}
			Setting::Toggle(flag, event) => {
				*flag = value != 0;
				event(*flag)
			}
			Setting::Zoom(mode) => {
				*mode = ZOOM_MODES[value as usize];
				MenuEvent::SetZoomMode { value: *mode }
			}
			Setting::Back => return None,
		})
	}

	pub fn think(&mut self, input: &Input, events: &mut Vec<MenuEvent>) {
		if input.start.is_pressed() {
			events.push(MenuEvent::ResumePlay);
		}
		else if input.b.is_pressed() {
			events.push(MenuEvent::CloseMenu);
		}
		else if input.up.is_pressed() && self.selected > 0 {
			self.selected -= 1;
			events.push(MenuEvent::CursorMove);
		}
		else if input.down.is_pressed() && self.selected as usize + 1 < self.items().len() {
			self.selected += 1;
			events.push(MenuEvent::CursorMove);
		}
		else if let Some(event) = self.change(input) {
			events.push(event);
			events.push(MenuEvent::CursorSelect);
		}
	}

	pub fn draw(&mut self, g: &mut dyn shade::IGraphics, resx: &Resources) {
		use shade::d2::TextAlign::*;
		use layout::Unit::Abs;

		let mut buf = shade::d2::TextBuffer::new();
		buf.blend_mode = shade::BlendMode::Alpha;
		buf.shader = Some(&*resx.font.shader);

		let rect = resx.viewport.cast();
		buf.uniform.transform = Transform2f::ortho(rect);
		buf.uniform.texture = &*resx.font.texture;

		let size = resx.font_size();
		let mut scribe = shade::d2::Scribe {
			font_size: size,
			line_height: size * 1.25,
			..Default::default()
		};
		let selected = self.selected as usize;
		let items = self.items();
		let mut y = rect.mins.y + (rect.height() - items.len() as f32 * scribe.line_height) * 0.5;
		for (i, (label, setting)) in items.into_iter().enumerate() {
			let row = Bounds2!(rect.mins.x, y, rect.maxs.x, y + scribe.line_height);
			y += scribe.line_height;
			scribe.color = if i == selected { Vec4(255, 255, 255, 255) } else { Vec4(160, 160, 160, 255) };
			if matches!(setting, Setting::Back) {
				buf.text_box(&resx.font, &scribe, &row, MiddleCenter, label);
				continue;
			}

			let [name, _, left, value, right] = draw::flexh(row, None, layout::Justify::Center,
				&[Abs(size * 8.5), Abs(size * 0.5), Abs(size), Abs(size * 3.75), Abs(size)]);
			buf.text_box(&resx.font, &scribe, &name, MiddleRight, label);
			buf.text_box(&resx.font, &scribe, &value, MiddleCenter, setting.text());
			if i == selected {
				let (current, max) = setting.position();
				buf.text_box(&resx.font, &scribe, &left, MiddleCenter, if current > 0 { "◀" } else { "\x1b[color=#888]◁" });
				buf.text_box(&resx.font, &scribe, &right, MiddleCenter, if current < max { "▶" } else { "\x1b[color=#888]▷" });
			}
		}

		buf.draw(g);
	}
}
