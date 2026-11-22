use super::*;

pub const PICKUP_DURATION: f64 = 0.40;
pub const TELEPORT_DURATION: f64 = 0.32;

const DIRECTIONS: [Vec2f; 8] = [
	Vec2(0.97, 0.24),
	Vec2(0.62, 0.78),
	Vec2(-0.17, 0.98),
	Vec2(-0.74, 0.67),
	Vec2(-0.99, -0.12),
	Vec2(-0.54, -0.84),
	Vec2(0.22, -0.97),
	Vec2(0.81, -0.58),
];

pub fn draw_pickup(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, center: Vec3f, item: chipcore::ItemPickup, age: f64) {
	use chipcore::ItemPickup::*;
	let (bright, saturated) = match item {
		Chip => ([219, 255, 240], [49, 177, 154]),
		BlueKey | Flippers => ([180, 238, 255], [55, 137, 239]),
		RedKey | FireBoots => ([255, 220, 194], [228, 86, 56]),
		GreenKey => ([222, 255, 166], [87, 172, 53]),
		YellowKey => ([255, 249, 175], [233, 161, 45]),
		IceSkates => ([229, 250, 255], [91, 161, 204]),
		SuctionBoots => ([251, 223, 255], [159, 97, 205]),
	};
	for (index, direction) in DIRECTIONS.iter().copied().enumerate() {
		let lifetime = PICKUP_DURATION - (index % 3) as f64 * 0.04;
		let t = (age / lifetime) as f32;
		if !(0.0..1.0).contains(&t) {
			continue;
		}
		let eased = t * (2.0 - t);
		let spread = 6.0 + (7.0 + (index % 3) as f32 * 0.5) * eased;
		let lift = 10.0 * eased;
		let offset = Vec3(direction.x * spread, direction.y * spread - 2.0 * t, lift);
		let pos = center + offset;
		let alpha = (255.0 * (1.0 - t * t * t)) as u8;
		if index % 3 == 0 && t < 0.50 {
			// Short, square-ended glints at the start of the pickup.
			pixel_quad(cv, pos + Vec3(-1.0, 0.0, 0.0), Vec2(3.0, 1.0), with_alpha(bright, alpha));
			pixel_quad(cv, pos + Vec3(0.0, -1.0, 0.0), Vec2(1.0, 1.0), with_alpha(saturated, alpha));
			pixel_quad(cv, pos + Vec3(0.0, 1.0, 0.0), Vec2(1.0, 1.0), with_alpha(saturated, alpha));
		}
		else {
			let size = if t < 0.55 { 2.0 } else { 1.0 };
			let color = if index % 2 == 0 { bright } else { saturated };
			pixel_quad(cv, pos, Vec2(size, size), with_alpha(color, alpha));
		}
	}
}

pub fn draw_teleport(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, center: Vec3f, age: f64, arriving: bool) {
	let t = (age / TELEPORT_DURATION) as f32;
	if !(0.0..1.0).contains(&t) {
		return;
	}

	let eased = t * (2.0 - t);
	let (radius, height, turn, tail, bright, accent) = if arriving {
		(5.0 + 12.0 * eased, 5.0 + 7.0 * eased, 0.65 * t, -1.0, [235, 248, 255], [108, 128, 245])
	}
	else {
		(14.0 - 11.0 * t * t, 4.0 * (1.0 - t), -0.65 * t, 1.0, [196, 252, 255], [52, 130, 229])
	};
	let (sin, cos) = turn.sin_cos();
	let alpha = (255.0 * (1.0 - t * t)) as u8;
	for (index, direction) in DIRECTIONS.iter().copied().enumerate() {
		let step = Vec2(direction.x * cos - direction.y * sin, direction.x * sin + direction.y * cos);
		let pos = center + (step * radius).vec3(height);
		let size = if t < 0.5 && index % 2 == 0 { 3.0 } else if t < 0.72 { 2.0 } else { 1.0 };
		let color = if index % 2 == 0 { bright } else { accent };
		pixel_quad(cv, pos, Vec2::dup(size), with_alpha(color, alpha));
		if index % 2 == 0 && t < 0.58 {
			let streak = if step.x.abs() > step.y.abs() { Vec2(3.0, 1.0) } else { Vec2(1.0, 3.0) };
			pixel_quad(cv, pos + (step * (4.0 * tail)).vec3(0.0), streak, with_alpha(accent, alpha - alpha / 4));
		}
	}
	if arriving && t < 0.24 {
		let color = with_alpha(bright, (255.0 * (1.0 - t / 0.24)) as u8);
		pixel_quad(cv, center + Vec3(-3.0, 0.0, 12.0), Vec2(7.0, 1.0), color);
		pixel_quad(cv, center + Vec3(0.0, -3.0, 12.0), Vec2(1.0, 7.0), color);
	}
}

fn with_alpha([red, green, blue]: [u8; 3], alpha: u8) -> [u8; 4] {
	[red, green, blue, alpha]
}

/// Draw a rectangle on the sprite pixel grid with the particle pass's white texture.
fn pixel_quad(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, pos: Vec3f, size: Vec2f, color: [u8; 4]) {
	if color[3] == 0 {
		return;
	}
	let pos = pos.map(f32::round);
	let uv = Vec2(0.5, 0.5);
	let mut quad = cv.begin(shade::PrimType::Triangles, 4, 2);
	quad.add_indices_quad();
	quad.add_vertices(&[
		Vertex { pos, uv, color },
		Vertex { pos: pos + Vec3(0.0, size.y, 0.0), uv, color },
		Vertex { pos: pos + size.vec3(0.0), uv, color },
		Vertex { pos: pos + Vec3(size.x, 0.0, 0.0), uv, color },
	]);
}
