use super::*;
use std::fmt::Write;

fn trophy_icon(trophy: Option<chipty::Trophy>) -> &'static str {
	match trophy {
		Some(chipty::Trophy::Author) => "\x1b[color=#8B5CF6]🏆\x1b[color=fff]",
		Some(chipty::Trophy::Gold) => "\x1b[color=#FFD700]🏆\x1b[color=fff]",
		Some(chipty::Trophy::Silver) => "\x1b[color=#C9CDD1]🏆\x1b[color=fff]",
		Some(chipty::Trophy::Bronze) => "\x1b[color=#CD7F32]🏆\x1b[color=fff]",
		None => "",
	}
}

#[derive(Default)]
struct TrophyColumns {
	labels: String,
	values: String,
	icons: String,
}
impl TrophyColumns {
	fn row(&mut self, label: impl fmt::Display, value: impl fmt::Display, trophy: Option<chipty::Trophy>) {
		writeln!(self.labels, "{}", label).unwrap();
		writeln!(self.values, "{}", value).unwrap();
		writeln!(self.icons, "{}", trophy_icon(trophy)).unwrap();
	}
}

struct DrawTrophyValues {
	high_score: i32,
	trophy: Option<chipty::Trophy>,
	next: Option<(chipty::Trophy, i32)>,
}
impl DrawTrophyValues {
	fn new(high_score: i32, values: Option<&chipty::TrophyValues>) -> DrawTrophyValues {
		let Some(values) = values else {
			return DrawTrophyValues { high_score, trophy: None, next: None };
		};

		let trophy = if high_score < 0 { None }
		else if high_score <= values.author && values.author >= 0 { Some(chipty::Trophy::Author) }
		else if high_score <= values.gold && values.gold >= 0 { Some(chipty::Trophy::Gold) }
		else if high_score <= values.silver && values.silver >= 0 { Some(chipty::Trophy::Silver) }
		else if high_score <= values.bronze && values.bronze >= 0 { Some(chipty::Trophy::Bronze) }
		else { None };

		let next = if values.bronze >= 0 && high_score > values.bronze {
			Some((chipty::Trophy::Bronze, values.bronze))
		}
		else if values.silver >= 0 && high_score > values.silver {
			Some((chipty::Trophy::Silver, values.silver))
		}
		else if values.gold >= 0 && high_score > values.gold {
			Some((chipty::Trophy::Gold, values.gold))
		}
		else if values.author >= 0 && high_score > values.author {
			Some((chipty::Trophy::Author, values.author))
		}
		else {
			None
		};
		DrawTrophyValues { high_score, trophy, next }
	}
}

pub struct DrawTrophies {
	level_number: i32,
	level_name: String,
	level_author: Option<String>,
	attempts: i32,
	tick: DrawTrophyValues,
	steps: DrawTrophyValues,
}
impl DrawTrophies {
	pub fn new(level_number: i32, level: &chipty::LevelDto, save_data: &play::SaveData) -> DrawTrophies {
		let tick_high_score = save_data.get_time_high_score(level_number);
		let steps_high_score = save_data.get_steps_high_score(level_number);
		let tick_values = level.trophies.as_ref().map(|m| &m.ticks);
		let steps_values = level.trophies.as_ref().map(|m| &m.steps);
		let attempts = save_data.get_attempts(level_number);
		DrawTrophies {
			level_number,
			level_name: level.name.clone(),
			level_author: level.author.clone(),
			attempts,
			tick: DrawTrophyValues::new(tick_high_score, tick_values),
			steps: DrawTrophyValues::new(steps_high_score, steps_values),
		}
	}

	fn columns(&self) -> TrophyColumns {
		let mut columns = TrophyColumns::default();
		columns.row(format_args!("Level {}:", self.level_number), "", None);
		columns.row(format_args!("\x1b[color=#ff0]{}\x1b[color=#fff]", self.level_name), "", None);
		if let Some(author) = &self.level_author {
			columns.row(format_args!("By \x1b[color=#00FFD1]{}\x1b[color=#fff]", author), "", None);
		}

		columns.row("", "", None);
		columns.row("Attempts:", self.attempts, None);
		if self.tick.high_score >= 0 {
			columns.row("Best time:", chipcore::FmtTime(self.tick.high_score), self.tick.trophy);
		}
		if self.steps.high_score >= 0 {
			columns.row("Least steps:", self.steps.high_score, self.steps.trophy);
		}

		columns.row("", "", None);
		if let Some((trophy, ticks)) = self.tick.next {
			columns.row(format_args!("{} time:", trophy.to_str()), chipcore::FmtTime(ticks), Some(trophy));
		}
		if let Some((trophy, steps)) = self.steps.next {
			columns.row(format_args!("{} steps:", trophy.to_str()), steps, Some(trophy));
		}
		columns
	}

	pub fn draw<'a>(&self, buf: &mut shade::d2::TextBuffer<'a>, panel: &Bounds2<f32>, resx: &'a Resources) {
		let size = resx.font_size();

		let mut scribe = shade::d2::Scribe {
			font_size: size * 0.75,
			line_height: size * 0.75 / 32.0 * 40.0,
			color: Vec4(255, 255, 255, 255),
			..Default::default()
		};

		let columns = self.columns();
		let [left, _, right] = draw::flexh(*panel, None, layout::Justify::Center, &[layout::Unit::Fr(2.0), layout::Unit::Abs(size * 0.5), layout::Unit::Fr(1.0)]);
		buf.text_box(&resx.font, &scribe, &left, shade::d2::TextAlign::TopLeft, &columns.labels);
		scribe.color = Vec4(0, 255, 128, 255);
		buf.text_box(&resx.font, &scribe, &left, shade::d2::TextAlign::TopRight, &columns.values);
		buf.text_box(&resx.font, &scribe, &right, shade::d2::TextAlign::TopLeft, &columns.icons);
	}
}
