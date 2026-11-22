use super::*;
use chipty::{SpriteId, Terrain};

const TILE_SIZE: f32 = 32.0;
const TEXELS_PER_TILE: i32 = 4;
const LIGHT_ANIMATION_HZ: f64 = 30.0;

// Spark centers and relative brightness in the four BombA atlas frames.
const BOMB_FUSE: [(Vec2f, f32); 4] = [
	(Vec2(7.0, 12.0), 0.72),
	(Vec2(6.5, 10.5), 0.84),
	(Vec2(6.5, 11.5), 0.90),
	(Vec2(5.75, 11.0), 0.83),
];

#[derive(Default)]
pub(super) struct LightMap {
	texture: Option<Box<dyn shade::Texture2D>>,
	extent: Vec2f,
	lights: Vec<Light>,
	rendered_lights: Vec<Light>,
}

#[derive(Clone, PartialEq)]
struct Light {
	pos: Vec2f,
	radius: f32,
	color: [u8; 4],
}

impl LightMap {
	pub(super) fn sample(&self) -> Option<(&dyn shade::Texture2D, Vec2f)> {
		if self.lights.is_empty() {
			return None;
		}
		Some((self.texture.as_deref()?, self.extent.map(f32::recip)))
	}

	pub(super) fn render(
		&mut self,
		g: &mut dyn shade::IGraphics,
		resx: &Resources,
		field: &RenderField,
		objects: &ObjectMap,
		time: f64,
		vision: Option<(Vec2f, f32)>,
		enabled: bool,
	) {
		self.lights.clear();
		if !enabled {
			return;
		}
		// Reuse the map between animation steps. Changes in visibility or emitters still render immediately.
		let time = (time * LIGHT_ANIMATION_HZ).floor() / LIGHT_ANIMATION_HZ;
		let size = Vec2(field.width, field.height);
		let mut tiles = Bounds2::vec(size);
		if let Some((center, extent)) = vision {
			let half = Vec2f::dup(extent);
			tiles.mins = ((center - half) / TILE_SIZE).map(|v| v.floor() as i32).max(tiles.mins);
			tiles.maxs = ((center + half) / TILE_SIZE).map(|v| v.ceil() as i32).min(tiles.maxs);
		}
		for y in tiles.mins.y..tiles.maxs.y {
			for x in tiles.mins.x..tiles.maxs.x {
				let tile_pos = Vec2(x, y);
				let pos = (tile_pos.cast::<f32>() + Vec2f::dup(0.5)) * TILE_SIZE;
				let phase = time + x as f64 * 0.13 + y as f64 * 0.23;
				match field.get_terrain(tile_pos) {
					Terrain::Water if is_surface_edge(field, tile_pos, |tile| tile == Terrain::Water) =>
						self.add(pos, 47.0, [30, 148, 255], 0.72 + 0.07 * (phase * 1.7).sin() as f32, vision),
					tile if is_ice(tile) && is_surface_edge(field, tile_pos, is_ice) =>
						self.add(pos, 34.0, [83, 168, 255], 0.34, vision),
					tile if is_force_floor(tile) && is_surface_edge(field, tile_pos, is_force_floor) =>
						self.add(pos, 34.0, [88, 255, 121], 0.32, vision),
					Terrain::Teleport =>
						self.add(pos, 44.0, [48, 207, 255], 0.55 + 0.10 * (phase * 3.0).sin() as f32, vision),
					Terrain::Exit | Terrain::FakeExit =>
						self.add(pos, 55.0, [70, 118, 255], 0.87 + 0.11 * (phase * 3.4).sin() as f32, vision),
					_ => {}
				}
			}
		}
		for obj in objects.values().map(|obj| &obj.data) {
			self.add_object(obj, time, vision);
		}
		if self.lights.is_empty() {
			return;
		}

		let extent = size.cast::<f32>() * TILE_SIZE;
		if self.extent == extent && self.lights == self.rendered_lights {
			return;
		}
		self.extent = extent;
		let size = size * TEXELS_PER_TILE;
		let info = shade::Texture2DInfo {
			width: size.x,
			height: size.y,
			format: shade::TextureFormat::RGBA8,
			props: shade::TextureProps {
				usage: shade::TextureUsage!(COLOR_TARGET | SAMPLED),
				..Default::default()
			},
		};
		g.texture2d_ensure(&mut self.texture, &info);
		let texture = self.texture.as_deref().unwrap();
		g.begin(&shade::BeginArgs::Immediate {
			viewport: Bounds2::vec(size),
			color: &[texture],
			levels: None,
			depth: None,
		});
		g.clear(&shade::ClearArgs { color: Some(Vec4f::ZERO), ..Default::default() });
		for lights in self.lights.chunks(u16::MAX as usize / 4) {
			let mut cv = shade::im::DrawBuilder::<Vertex, Uniform>::new();
			cv.shader = Some(resx.shader_environment.as_ref());
			cv.blend_mode = shade::BlendMode::Screen;
			cv.uniform.environment_uv_scale = self.extent.map(f32::recip);
			for light in lights {
				let mut quad = cv.begin(shade::PrimType::Triangles, 4, 2);
				quad.add_indices_quad();
				for uv in [Vec2(-1.0, -1.0), Vec2(-1.0, 1.0), Vec2(1.0, 1.0), Vec2(1.0, -1.0)] {
					quad.add_vertex(Vertex { pos: (light.pos + uv * light.radius).vec3(0.0), uv, color: light.color });
				}
			}
			cv.draw(g);
		}
		g.end();
		self.rendered_lights.clone_from(&self.lights);
	}

	fn add_object(&mut self, obj: &ObjectData, time: f64, vision: Option<(Vec2f, f32)>) {
		// Skip assist overlays and grayscale clone templates.
		if !obj.depth_test || obj.greyscale {
			return;
		}
		let (pos, radius, color, strength) = match obj.sprite {
			SpriteId::FireA => {
				let pos = obj.pos.xy() + Vec2(16.0, 18.0);
				let phase = time + pos.x as f64 * 0.013 + pos.y as f64 * 0.022;
				let flicker = 0.86 + 0.08 * (phase * 5.5).sin() + 0.05 * (phase * 10.7).sin();
				(pos, 48.0, [255, 122, 32], flicker as f32)
			}
			SpriteId::Fireball | SpriteId::FireballA =>
				(obj.pos.xy() + Vec2(16.0, 16.0), 39.0, [255, 112, 29], 0.80),
			SpriteId::Bomb | SpriteId::BombA => {
				let frame = if obj.sprite == SpriteId::BombA { obj.frame as usize % BOMB_FUSE.len() } else { 0 };
				let (offset, strength) = BOMB_FUSE[frame];
				(obj.pos.xy() + offset, 30.0, [255, 177, 65], strength)
			}
			_ => return,
		};
		self.add(pos, radius, color, strength * obj.alpha, vision);
	}

	fn add(&mut self, pos: Vec2f, radius: f32, [r, g, b]: [u8; 3], strength: f32, vision: Option<(Vec2f, f32)>) {
		let visibility = vision.map_or(1.0, |(center, extent)| {
			let delta = (pos - center).abs();
			((extent - delta.x.max(delta.y)) / (TILE_SIZE * 0.5)).clamp(0.0, 1.0)
		});
		let alpha = (255.0 * strength * visibility) as u8;
		if alpha > 0 {
			self.lights.push(Light { pos, radius, color: [r, g, b, alpha] });
		}
	}
}

fn is_ice(tile: Terrain) -> bool {
	matches!(tile, Terrain::Ice | Terrain::IceNW | Terrain::IceNE | Terrain::IceSW | Terrain::IceSE)
}

fn is_force_floor(tile: Terrain) -> bool {
	matches!(tile, Terrain::ForceN | Terrain::ForceW | Terrain::ForceS | Terrain::ForceE | Terrain::ForceRandom)
}

fn is_surface_edge(field: &RenderField, pos: Vec2i, same_surface: impl Fn(Terrain) -> bool) -> bool {
	// Restrict spill to the perimeter of each patch to keep overlapping lights in check.
	[Vec2i::X, -Vec2i::X, Vec2i::Y, -Vec2i::Y].iter().any(|&off| {
		!same_surface(field.get_terrain(pos + off))
	})
}
