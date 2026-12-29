use super::*;
use chipty::{SpriteId, Terrain};

// Vertex definition

#[derive(Copy, Clone, Debug, Default, dataview::Pod)]
#[repr(C)]
pub struct Vertex {
	pub pos: Vec3<f32>,
	pub uv: Vec2<f32>,
	pub color: [u8; 4],
}

unsafe impl shade::TVertex for Vertex {
	const LAYOUT: &'static shade::VertexLayout = &shade::VertexLayout {
		size: std::mem::size_of::<Vertex>() as u16,
		alignment: std::mem::align_of::<Vertex>() as u16,
		attributes: &[
			shade::VertexAttribute {
				name: "a_pos",
				format: shade::VertexAttributeFormat::F32v3,
				offset: dataview::offset_of!(Vertex.pos) as u16,
			},
			shade::VertexAttribute {
				name: "a_texcoord",
				format: shade::VertexAttributeFormat::F32v2,
				offset: dataview::offset_of!(Vertex.uv) as u16,
			},
			shade::VertexAttribute {
				name: "a_color",
				format: shade::VertexAttributeFormat::U8Normv4,
				offset: dataview::offset_of!(Vertex.color) as u16,
			},
		],
	};
}

#[derive(Clone, Debug, PartialEq)]
pub struct Uniform<'a> {
	pub transform: Mat4f,
	pub texture: &'a dyn shade::Texture2D,
	pub greyscale: f32,
	pub water_surface: bool,
	/// Offset and repeat length of the ice reflection in pixels. Zero length disables it.
	pub ice_shine: Vec2f,
	pub vision_center: Vec2f,
	pub vision_half_extent: f32,

	pub shadow_map: &'a dyn shade::Texture2D,
	pub light_matrix: Mat4f,
	pub shadow_bias: f32,
	pub shadow_tint: Vec3f,

	pub environment_map: &'a dyn shade::Texture2D,
	pub environment_uv_scale: Vec2f,
}

impl Default for Uniform<'_> {
	fn default() -> Self {
		Uniform {
			transform: Mat4::IDENTITY,
			texture: &shade::DefaultTexture2D,
			greyscale: 0.0,
			water_surface: false,
			ice_shine: Vec2f::ZERO,
			vision_center: Vec2::ZERO,
			vision_half_extent: 1.0e9,

			shadow_map: &shade::DefaultTexture2D,
			light_matrix: Mat4::IDENTITY,
			shadow_bias: 0.002,
			shadow_tint: Vec3(0.75, 0.80, 0.90),

			environment_map: &shade::DefaultTexture2D,
			environment_uv_scale: Vec2::ZERO,
		}
	}
}

impl shade::UniformVisitor for Uniform<'_> {
	fn visit(&self, set: &mut dyn shade::UniformSetter) {
		set.value("u_transform", &self.transform);
		set.value("u_tex", self.texture);
		set.value("u_greyscale", &self.greyscale);
		set.value("u_water_surface", &(self.water_surface as i32));
		set.value("u_ice_shine", &self.ice_shine);
		set.value("u_vision_center", &self.vision_center);
		set.value("u_vision_half_extent", &self.vision_half_extent);
		set.value("u_shadow_map", self.shadow_map);
		set.value("u_light_matrix", &self.light_matrix);
		set.value("u_shadow_bias", &self.shadow_bias);
		set.value("u_shadow_tint", &self.shadow_tint);
		set.value("u_environment_map", self.environment_map);
		set.value("u_environment_uv_scale", &self.environment_uv_scale);
	}
}

const T_S: f32 = 32.0; // TILE SIZE

pub struct ModelData {
	pub vertices: &'static [Vertex],
	pub indices: &'static [u32],
}

impl ModelData {
	pub const FLOOR: ModelData = ModelData {
		vertices: &[
			Vertex { pos: Vec3(0.0, 0.0, 0.0), uv: Vec2(0.0, 0.0), color: [255, 255, 255, 255] },
			Vertex { pos: Vec3(0.0, T_S, 0.0), uv: Vec2(0.0, 1.0), color: [255, 255, 255, 255] },
			Vertex { pos: Vec3(T_S, T_S, 0.0), uv: Vec2(1.0, 1.0), color: [255, 255, 255, 255] },
			Vertex { pos: Vec3(T_S, 0.0, 0.0), uv: Vec2(1.0, 0.0), color: [255, 255, 255, 255] },
		],
		indices: &[0, 1, 2, 0, 2, 3],
	};

	pub const WALL: ModelData = {
		const S: f32 = 4.0;
		const H: f32 = 20.0;
		ModelData {
			vertices: &[
				Vertex { pos: Vec3(0.0, 0.0, 0.0), uv: Vec2(0.0, 0.0), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(0.0, T_S, 0.0), uv: Vec2(0.0, 1.0), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(T_S, T_S, 0.0), uv: Vec2(1.0, 1.0), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(T_S, 0.0, 0.0), uv: Vec2(1.0, 0.0), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(      S,       S,   H), uv: Vec2(0.0, 0.1), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(      S, T_S - S,   H), uv: Vec2(0.0, 0.9), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(T_S - S, T_S - S,   H), uv: Vec2(0.9, 0.9), color: [255, 255, 255, 255] },
				Vertex { pos: Vec3(T_S - S,       S,   H), uv: Vec2(0.9, 0.1), color: [255, 255, 255, 255] },
			],
			indices: &[
				0, 1, 4, 4, 1, 5,
				1, 2, 5, 5, 2, 6,
				2, 3, 6, 6, 3, 7,
				3, 0, 7, 7, 0, 4,
				4, 6, 7, 4, 5, 6,
			],
		}
	};

	pub const SPRITE: ModelData = ModelData {
		vertices: &[
			Vertex { pos: Vec3(0.0, 0.0, 20.0), uv: Vec2(0.0, 0.0), color: [255, 255, 255, 255] },
			Vertex { pos: Vec3(0.0, T_S, 20.0), uv: Vec2(0.0, 1.0), color: [255, 255, 255, 255] },
			Vertex { pos: Vec3(T_S, T_S, 20.0), uv: Vec2(1.0, 1.0), color: [255, 255, 255, 255] },
			Vertex { pos: Vec3(T_S, 0.0, 20.0), uv: Vec2(1.0, 0.0), color: [255, 255, 255, 255] },
		],
		indices: &[0, 1, 2, 0, 2, 3],
	};

	pub const SPRITE_SHADOW: ModelData = ModelData {
		vertices: &[
			Vertex { pos: Vec3(0.0, 0.0, 0.5), uv: Vec2(0.0, 0.0), color: [0, 0, 0, 128] },
			Vertex { pos: Vec3(0.0, T_S, 0.5), uv: Vec2(0.0, 1.0), color: [0, 0, 0, 128] },
			Vertex { pos: Vec3(T_S, T_S, 0.5), uv: Vec2(1.0, 1.0), color: [0, 0, 0, 128] },
			Vertex { pos: Vec3(T_S, 0.0, 0.5), uv: Vec2(1.0, 0.0), color: [0, 0, 0, 128] },
		],
		indices: &[0, 1, 2, 0, 2, 3],
	};
}

fn draw_floor(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, pos: Vec3<f32>, z1: f32, z2: f32, color: [u8; 4]) {
	let mut p = cv.begin(shade::PrimType::Triangles, 4, 2);

	p.add_indices_quad();

	let x = pos.x - spr.origin.x;
	let y = pos.y - spr.origin.y;
	let z1 = z1 + pos.z;
	let z2 = z2 + pos.z;

	p.add_vertex(Vertex {
		pos: Vec3(x, y, z2),
		uv: spr.top_left,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x, y + spr.height, z1),
		uv: spr.bottom_left,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width, y + spr.height, z1),
		uv: spr.bottom_right,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width, y, z2),
		uv: spr.top_right,
		color,
	});
}

fn draw_wall(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, pos: Vec3<f32>, base: f32, alpha: f32) {
	let mut p = cv.begin(shade::PrimType::Triangles, 8, 10);

	p.add_indices(&[
		0, 1, 4, 4, 1, 5,
		1, 2, 5, 5, 2, 6,
		2, 3, 6, 6, 3, 7,
		3, 0, 7, 7, 0, 4,
		4, 6, 7, 4, 5, 6,
	]);

	let x = pos.x;
	let y = pos.y;
	let z = pos.z;

	let s = 4.0 + base;//if matches!(sprite, data::Sprite::Wall) { 0.0 } else { 4.0 };
	let t = 4.0;
	let tall = 20.0; //if block.is_door() { 15.0 } else { 20.0 };

	let color = [255, 255, 255, (alpha * 255.0) as u8];

	p.add_vertex(Vertex {
		pos: Vec3(x + base, y + base, z),
		uv: spr.top_left,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + base, y + spr.height - base, z),
		uv: spr.bottom_left,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width - base, y + spr.height - base, z),
		uv: spr.bottom_right,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width - base, y + base, z),
		uv: spr.top_right,
		color,
	});

	p.add_vertex(Vertex {
		pos: Vec3(x + s, y + s, z + tall),
		uv: spr.top_left + Vec2(t, t),
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + s, y + spr.height - s, z + tall),
		uv: spr.bottom_left + Vec2(t, -t),
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width - s, y + spr.height - s, z + tall),
		uv: spr.bottom_right + Vec2(-t, -t),
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width - s, y + s, z + tall),
		uv: spr.top_right + Vec2(-t, t),
		color,
	});
}

fn draw_portal(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, pos: Vec3<f32>) {
	let mut p = cv.begin(shade::PrimType::Triangles, 5, 4);

	p.add_indices(&[0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 1]);

	let x = pos.x;
	let y = pos.y;
	let z = pos.z;

	let cx = x + spr.width * 0.5;
	let cy = y + spr.height * 0.5;

	let color = [255, 255, 255, 255];

	p.add_vertex(Vertex {
		pos: Vec3(cx, cy, z - 10.0),
		uv: (spr.top_left + spr.bottom_right) * 0.5,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x, y, z),
		uv: spr.top_left,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x, y + spr.height, z),
		uv: spr.bottom_left,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width, y + spr.height, z),
		uv: spr.bottom_right,
		color,
	});
	p.add_vertex(Vertex {
		pos: Vec3(x + spr.width, y, z),
		uv: spr.top_right,
		color,
	});
}

fn draw_sprite_mesh(
	cv: &mut shade::im::DrawBuilder<Vertex, Uniform>,
	spr: &SpriteUV,
	pos: Vec3f,
	face_dir: Option<chipty::Compass>,
	color: [u8; 4],
	points: &[(Vec2f, f32)],
	indices: &[u16],
) {
	let mut p = cv.begin(shade::PrimType::Triangles, points.len(), indices.len() / 3);
	p.add_indices(indices);
	let face_dir = face_dir.unwrap_or(chipty::Compass::Up);

	// Project the rotated XY coordinates onto the sprite so height never stretches the top view.
	let sprite_uv = |p: Vec2f| {
		let u = p.x / spr.width;
		let v = p.y / spr.height;
		let top = spr.top_left + (spr.top_right - spr.top_left) * u;
		let bottom = spr.bottom_left + (spr.bottom_right - spr.bottom_left) * u;
		top + (bottom - top) * v
	};

	let rotate = |p: Vec2f| {
		let c = Vec2f(spr.width, spr.height) * 0.5;
		let d = p - c;
		c + match face_dir {
			chipty::Compass::Up => d,
			chipty::Compass::Right => Vec2f(-d.y, d.x),
			chipty::Compass::Down => -d,
			chipty::Compass::Left => Vec2f(d.y, -d.x),
		}
	};

	for &(local_pos, z) in points {
		let local_pos = rotate(local_pos);
		p.add_vertex(Vertex {
			pos: pos + (local_pos - spr.origin).vec3(z),
			uv: sprite_uv(local_pos),
			color,
		});
	}
}

fn draw_tank(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, pos: Vec3f, face_dir: Option<chipty::Compass>, color: [u8; 4]) {
	let s = 8.0;
	let tall = 8.0;
	let points = [
		(Vec2f(0.0, 0.0), 0.0),
		(Vec2f(0.0, spr.height), 0.0),
		(Vec2f(spr.width, spr.height), 0.0),
		(Vec2f(spr.width, 0.0), 0.0),
		(Vec2f(s, 0.0), tall),
		(Vec2f(s, spr.height - s), tall),
		(Vec2f(spr.width - s, spr.height - s), tall),
		(Vec2f(spr.width - s, 0.0), tall),
	];

	draw_sprite_mesh(cv, spr, pos, face_dir, color, &points, &[
		0, 1, 4, 4, 1, 5,
		1, 2, 5, 5, 2, 6,
		2, 3, 6, 6, 3, 7,
		4, 6, 7, 4, 5, 6,
	]);
}

fn draw_glider(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, pos: Vec3f, face_dir: Option<chipty::Compass>, color: [u8; 4]) {
	let base = 12.0;
	let tail = 20.0;
	let mid = spr.width * 0.5;
	// Both wings fold from the low nose to the rear corners. Only the tail center rises.
	let points = [
		(Vec2f(0.0, 0.0), base),
		(Vec2f(0.0, spr.height), base),
		(Vec2f(mid, 0.0), base),
		(Vec2f(mid, spr.height), tail),
		(Vec2f(spr.width, 0.0), base),
		(Vec2f(spr.width, spr.height), base),
	];
	draw_sprite_mesh(cv, spr, pos, face_dir, color, &points, &[
		0, 1, 2, 1, 3, 2,
		2, 3, 5, 2, 5, 4,
	]);
}

fn draw_socket(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, pos: Vec3f, color: [u8; 4]) {
	// Continue the slopes into the transparent margin so filtering preserves the outline.
	// The sprite starts at (5, 5), two units up, and cuts the hole out of the flat rim.
	let points = [
		(Vec2f(3.0, 3.0), 0.0),
		(Vec2f(3.0, 29.0), 0.0),
		(Vec2f(29.0, 29.0), 0.0),
		(Vec2f(29.0, 3.0), 0.0),
		(Vec2f(11.0, 11.0), 8.0),
		(Vec2f(11.0, 21.0), 8.0),
		(Vec2f(21.0, 21.0), 8.0),
		(Vec2f(21.0, 11.0), 8.0),
	];
	draw_sprite_mesh(cv, spr, pos, None, color, &points, &[
		0, 1, 4, 4, 1, 5,
		1, 2, 5, 5, 2, 6,
		2, 3, 6, 6, 3, 7,
		3, 0, 7, 7, 0, 4,
		4, 5, 6, 4, 6, 7,
	]);
}

pub fn draw(
	cv: &mut shade::im::DrawBuilder<Vertex, Uniform>,
	camera: Option<&shade::d3::Camera>,
	resx: &Resources,
	pos: Vec3<f32>,
	sprite: chipty::SpriteId,
	model: chipty::ModelId,
	frame: u16,
	alpha: f32,
) {
	if alpha <= 0.0 || matches!(sprite, chipty::SpriteId::Blank) || matches!(model, chipty::ModelId::Empty) {
		return;
	}
	if let Some(camera) = camera {
		let bounds = Bounds3(pos, pos + Vec3(32.0, 32.0, 32.0));
		if !camera.is_visible(&bounds, None) {
			return;
		}
	}

	let spr = sprite_uv(&resx.sprites_atlas, sprite, frame);
	let face_dir = sprite.face_dir();
	let color = [255, 255, 255, (alpha * 255.0) as u8];

	match model {
		chipty::ModelId::Empty => (),
		chipty::ModelId::Floor => draw_floor(cv, &spr, pos, 0.0, 0.0, color),
		chipty::ModelId::Wall => draw_wall(cv, &spr, pos, 0.0, alpha),
		chipty::ModelId::ToggleWall => draw_wall(cv, &spr, pos, 2.0, alpha),
		chipty::ModelId::Sprite => draw_floor(cv, &spr, pos, 0.0, 20.0, color),
		chipty::ModelId::EndPortal => draw_portal(cv, &spr, pos),
		chipty::ModelId::FlatSprite => draw_floor(cv, &spr, pos, 3.0, 12.0, color),
		chipty::ModelId::ReallyFlatSprite => draw_floor(cv, &spr, pos, 6.0, 10.0, color),
		chipty::ModelId::FloorSprite => draw_floor(cv, &spr, pos, 1.0, 1.0, color),
		chipty::ModelId::Tank => draw_tank(cv, &spr, pos, face_dir, color),
		chipty::ModelId::Glider => draw_glider(cv, &spr, pos, face_dir, color),
		chipty::ModelId::Socket => draw_socket(cv, &spr, pos, color),
	}
}

pub fn draw_tile(cv: &mut shade::im::DrawBuilder::<render::Vertex, render::Uniform>, resx: &Resources, terrain: chipty::Terrain, pos: Vec3<f32>, tile_gfx: TileGfxFn) {
	let tile = tile_gfx(terrain);
	draw(cv, None, resx, pos, tile.sprite, tile.model, 0, 1.0);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldPass {
	Shadow,
	Classic,
	Enhanced,
}

impl FieldPass {
	pub(crate) fn scene(environment_effects: bool) -> Self {
		if environment_effects { Self::Enhanced } else { Self::Classic }
	}
}

pub(crate) fn draw_terrain(
	g: &mut shade::RenderPass<'_>,
	cv: &mut shade::im::DrawBuilder<Vertex, Uniform>,
	camera: &shade::d3::Camera,
	resx: &Resources,
	size: Vec2i,
	terrain_at: impl Fn(Vec2i) -> Terrain,
	tile_at: impl Fn(Terrain, u16) -> (TileGfx, u16),
	pass: FieldPass,
	time: f64,
) {
	let mut ice = Vec::new();
	let mut surfaces = Vec::new();
	let mut basin_sprites = None;
	let mut vertices = 0;
	let frame = (time * 8.0) as i32 as u16;
	// Scroll one tile every four seconds, independently of the sprite's animation cycle.
	let scroll = (time.rem_euclid(4.0) / 4.0) as f32 * T_S;
	cv.blend_mode = shade::BlendMode::Solid;
	for y in 0..size.y {
		for x in 0..size.x {
			let pos = Vec2(x, y);
			let terrain = terrain_at(pos);
			let origin = (pos.cast::<f32>() * T_S).vec3(0.0);
			if pass != FieldPass::Classic && is_water(terrain) {
				// Neither the surface nor the submerged geometry needs to cast a shadow.
				let bounds = Bounds3(origin - Vec3f::Z * WATER_DEPTH, origin + Vec3(T_S, T_S, 0.0));
				if pass == FieldPass::Shadow || !camera.is_visible(&bounds, None) {
					continue;
				}

				let (floor, wall) = basin_sprites.get_or_insert_with(|| (
					sprite_uv(&resx.sprites_atlas, SpriteId::Floor, 0),
					sprite_uv(&resx.sprites_atlas, SpriteId::Wall, 0),
				));
				draw_floor(cv, floor, origin, -WATER_DEPTH, -WATER_DEPTH, [40, 194, 255, 255]);
				vertices += 4;
				vertices += draw_banks(cv, wall, origin, pos, &terrain_at);
				surfaces.push(origin);
			}
			else {
				let (tile, frame) = tile_at(terrain, frame);
				if tile.model == chipty::ModelId::Empty || !camera.is_visible(&Bounds3(origin, origin + Vec3f::dup(T_S)), None) {
					continue;
				}
				if pass == FieldPass::Enhanced && is_ice(terrain) {
					ice.push((pos, tile.sprite));
					continue;
				}
				if let Some(dir) = force_direction(terrain).filter(|_| pass == FieldPass::Enhanced && scroll > 0.0) {
					let spr = sprite_uv(&resx.sprites_atlas, tile.sprite, frame);
					draw_force_floor(cv, &spr, origin, dir, scroll);
				} else {
					draw(cv, None, resx, origin, tile.sprite, tile.model, frame, 1.0);
				}
				vertices += 8; // A regular tile or two halves of a scrolling floor.
			}
			flush_if_needed(g, cv, &mut vertices);
		}
	}

	// Batch the ice together so the sheen is continuous across the entire sheet.
	if !ice.is_empty() {
		// Move with the eye, drifting eight pixels per second when the camera is still.
		let eye = camera.position;
		let period = 4.0 * T_S;
		let offset = (eye.x + eye.y) as f64 * 0.35 + time * 8.0;
		cv.uniform.ice_shine = Vec2(offset.floor().rem_euclid(period as f64) as f32, period);
		for (pos, sprite) in ice {
			let origin = (pos.cast::<f32>() * T_S).vec3(0.0);
			let spr = sprite_uv(&resx.sprites_atlas, sprite, 0);
			draw_floor(cv, &spr, origin, 0.0, 0.0, ice_edges(pos, &terrain_at));
			vertices += 4;
			flush_if_needed(g, cv, &mut vertices);
		}
		cv.uniform.ice_shine = Vec2f::ZERO;
	}

	// All opaque geometry must be in place before blending the animated surface.
	if !surfaces.is_empty() {
		let (tile, frame) = tile_at(Terrain::Water, frame);
		let surface = sprite_uv(&resx.sprites_atlas, tile.sprite, frame);
		cv.blend_mode = shade::BlendMode::Alpha;
		cv.uniform.water_surface = true;
		for origin in surfaces {
			draw_floor(cv, &surface, origin, 0.0, 0.0, [255; 4]);
			vertices += 4;
			flush_if_needed(g, cv, &mut vertices);
		}
		cv.uniform.water_surface = false;
	}
}

// DrawBuilder uses 16-bit indices. Leave room for overlays and objects in the last batch.
fn flush_if_needed(g: &mut shade::RenderPass<'_>, cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, vertices: &mut usize) {
	if *vertices < 32768 {
		return;
	}
	cv.draw(g);
	let state = (cv.shader, cv.uniform.clone(), cv.depth_test, cv.cull_mode, cv.blend_mode);
	cv.clear();
	(cv.shader, cv.uniform, cv.depth_test, cv.cull_mode, cv.blend_mode) = state;
	*vertices = 0;
}

pub(super) fn force_direction(terrain: Terrain) -> Option<Vec2f> {
	match terrain {
		Terrain::ForceN => Some(-Vec2f::Y),
		Terrain::ForceW => Some(-Vec2f::X),
		Terrain::ForceS => Some(Vec2f::Y),
		Terrain::ForceE => Some(Vec2f::X),
		_ => None,
	}
}

fn draw_force_floor(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, spr: &SpriteUV, origin: Vec3f, dir: Vec2f, scroll: f32) {
	// Clip two copies to the tile so wrapping never samples a neighboring atlas sprite.
	let u = (spr.top_right - spr.top_left) / T_S;
	let v = (spr.bottom_left - spr.top_left) / T_S;
	for distance in [scroll, scroll - T_S] {
		let shift = dir * distance;
		let dst = shift.max(Vec2f::ZERO);
		let src = dst - shift;
		let size = Vec2f::dup(T_S) - shift.abs();
		let uv = spr.top_left + u * src.x + v * src.y;
		let part = SpriteUV {
			top_left: uv,
			top_right: uv + u * size.x,
			bottom_left: uv + v * size.y,
			bottom_right: uv + u * size.x + v * size.y,
			width: size.x,
			height: size.y,
			origin: Vec2f::ZERO,
		};
		draw_floor(cv, &part, origin + dst.vec3(0.0), 0.0, 0.0, [255; 4]);
	}
}

pub(super) fn is_ice(tile: Terrain) -> bool {
	matches!(tile, Terrain::Ice | Terrain::IceNW | Terrain::IceNE | Terrain::IceSW | Terrain::IceSE)
}

// Ice uses the four vertex color channels as west, north, east and south edge flags.
fn ice_edges(pos: Vec2i, terrain_at: impl Fn(Vec2i) -> Terrain) -> [u8; 4] {
	[-Vec2i::X, -Vec2i::Y, Vec2i::X, Vec2i::Y].map(|dir| {
		if is_ice(terrain_at(pos + dir)) { 0 } else { 255 }
	})
}

pub(crate) const WATER_DEPTH: f32 = 18.0;
const BANK_WIDTH: f32 = 4.0;
const BANK_RIM: [u8; 4] = [47, 105, 220, 255];
const BANK_DEEP: [u8; 4] = [9, 29, 100, 255];

fn is_water(terrain: Terrain) -> bool {
	matches!(terrain, Terrain::Water | Terrain::LilyPad | Terrain::WaterHazard)
}

fn draw_banks(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, wall: &SpriteUV, origin: Vec3f, pos: Vec2i, terrain_at: impl Fn(Vec2i) -> Terrain) -> usize {
	let dirs = [-Vec2i::X, Vec2i::Y, Vec2i::X, -Vec2i::Y];
	let water = dirs.map(|dir| is_water(terrain_at(pos + dir)));
	let mut vertices = 0;
	for (i, dir) in dirs.into_iter().enumerate() {
		let next = (i + 1) % dirs.len();
		if !water[i] {
			draw_bank(cv, wall, origin, dir.cast());
			vertices += 6;
		}
		// Two water neighbors leave a gap between their banks around a dry diagonal.
		else if water[next] && !is_water(terrain_at(pos + dir + dirs[next])) {
			draw_bank_corner(cv, wall, origin, dir.cast(), dirs[next].cast());
			vertices += 6;
		}
	}
	vertices
}

fn draw_bank(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, wall: &SpriteUV, origin: Vec3f, dir: Vec2f) {
	// Slope inward by four pixels so the shore is visible even from directly above.
	let center = origin + ((Vec2f::dup(1.0) + dir) * (T_S * 0.5)).vec3(0.0);
	let along = Vec2(dir.y, -dir.x).vec3(0.0) * (T_S * 0.5);
	let a = center - along;
	let b = center + along;
	let down = Vec3(0.0, 0.0, -WATER_DEPTH);
	let slope = down - dir.vec3(0.0) * BANK_WIDTH;

	// Cap the ends where the bank stops in the middle of a pool.
	let mut p = cv.begin(shade::PrimType::Triangles, 6, 4);
	p.add_indices(&[0, 1, 2, 0, 2, 3, 0, 3, 4, 1, 5, 2]);
	p.add_vertices(&[
		Vertex { pos: a, uv: wall.top_left, color: BANK_RIM },
		Vertex { pos: b, uv: wall.top_right, color: BANK_RIM },
		Vertex { pos: b + slope, uv: wall.bottom_right, color: BANK_DEEP },
		Vertex { pos: a + slope, uv: wall.bottom_left, color: BANK_DEEP },
		Vertex { pos: a + down, uv: wall.bottom_left, color: BANK_DEEP },
		Vertex { pos: b + down, uv: wall.bottom_right, color: BANK_DEEP },
	]);
}

fn draw_bank_corner(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, wall: &SpriteUV, origin: Vec3f, dir: Vec2f, next: Vec2f) {
	let corner = origin + ((Vec2f::dup(1.0) + dir + next) * (T_S * 0.5)).vec3(0.0);
	let base = corner - Vec3f::Z * WATER_DEPTH;
	let a = base - dir.vec3(0.0) * BANK_WIDTH;
	let b = base - next.vec3(0.0) * BANK_WIDTH;
	let tip = base - (dir + next).vec3(0.0) * BANK_WIDTH;

	// Continue the texture from each bank's end up to the diagonal seam.
	let u = (wall.bottom_right - wall.bottom_left) * (BANK_WIDTH / T_S);
	let mut p = cv.begin(shade::PrimType::Triangles, 6, 2);
	p.add_indices(&[0, 1, 2, 3, 4, 5]);
	p.add_vertices(&[
		Vertex { pos: corner, uv: wall.top_left, color: BANK_RIM },
		Vertex { pos: a, uv: wall.bottom_left, color: BANK_DEEP },
		Vertex { pos: tip, uv: wall.bottom_left + u, color: BANK_DEEP },
		Vertex { pos: corner, uv: wall.top_right, color: BANK_RIM },
		Vertex { pos: tip, uv: wall.bottom_right - u, color: BANK_DEEP },
		Vertex { pos: b, uv: wall.bottom_right, color: BANK_DEEP },
	]);
}

pub(crate) fn draw_objects(cv: &mut shade::im::DrawBuilder<Vertex, Uniform>, camera: &shade::d3::Camera, fx: &RenderState, resx: &Resources) {
	// Collect and sort the objects by Y position
	// Some sprites are slightly offset in Y, so round to the nearest integer tile
	let mut sorted_objects: Vec<_> = fx.objects.values().map(|obj| &obj.data).collect();
	sorted_objects.sort_unstable_by_key(|obj| ((obj.pos.y / 32.0).round() as i32, obj.model, obj.pos.z as i32, obj.pos.x as i32));

	// Render the objects
	cv.blend_mode = shade::BlendMode::Alpha;
	for obj in &sorted_objects {
		// Grayscale the template entities
		cv.uniform.greyscale = if obj.greyscale { 1.0 } else { 0.0 };
		// Configure depth testing
		cv.depth_test = if obj.depth_test { Some(shade::Compare::LessEqual) } else { None };
		// Draw the object
		draw(cv, Some(camera), resx, obj.pos, obj.sprite, obj.model, obj.frame, obj.alpha);
	}
}
