use super::*;
#[derive(Clone, Default)]
pub struct RenderField {
	pub width: i32,
	pub height: i32,
	pub terrain: Vec<chipty::Terrain>,
}

impl RenderField {
	pub fn get_terrain(&self, pos: Vec2i) -> chipty::Terrain {
		let Vec2i { x, y } = pos;
		if x < 0 || y < 0 || x >= self.width || y >= self.height {
			return chipty::Terrain::Blank;
		}
		let index = (y * self.width + x) as usize;
		self.terrain.get(index).cloned().unwrap_or(chipty::Terrain::Blank)
	}
	pub fn set_terrain(&mut self, pos: Vec2i, terrain: chipty::Terrain) {
		let Vec2i { x, y } = pos;
		if x < 0 || y < 0 || x >= self.width || y >= self.height {
			return;
		}
		let index = (y * self.width + x) as usize;
		if let Some(ptr) = self.terrain.get_mut(index) {
			*ptr = terrain;
		}
	}
}

pub struct UpdateCtx {
	pub time: f64,
	pub dt: f64,
}

pub struct RenderState {
	pub objects: ObjectMap,
	pub field: RenderField,
	pub effects: Vec<Effect>,
	pub tiles: TileGfxFn,
	pub resx: RenderResources,
}

#[derive(Default)]
pub struct RenderResources {
	pub shadow_map: Option<Box<dyn shade::Texture2D>>,
	pub light_matrix: Mat4f,
	environment: lighting::LightMap,
}

impl Default for RenderState {
	fn default() -> Self {
		Self {
			objects: ObjectMap::default(),
			field: RenderField::default(),
			effects: Vec::new(),
			tiles: crate::play::tile_gfx,
			resx: RenderResources::default(),
		}
	}
}

impl Clone for RenderState {
	fn clone(&self) -> Self {
		Self {
			objects: self.objects.clone(),
			field: self.field.clone(),
			effects: self.effects.clone(),
			tiles: self.tiles,
			resx: RenderResources::default(),
		}
	}
}

impl RenderState {
	pub fn shadow_map(&self) -> &dyn shade::Texture2D {
		self.resx.shadow_map.as_deref().expect("shadow map texture has not been created")
	}

	pub fn clear(&mut self) {
		self.objects.clear();
		self.field.width = 0;
		self.field.height = 0;
		self.field.terrain.clear();
		self.effects.clear();
		self.resx.environment = lighting::LightMap::default();
	}
	pub fn update(&mut self, ctx: &UpdateCtx) {
		self.objects.retain(|_, obj| obj.update(ctx));
		self.effects.retain(|efx| ctx.time < efx.start + efx.duration());
	}
	pub fn draw(&mut self, g: &mut dyn shade::IGraphics, resx: &Resources, camera: &shade::d3::Camera, time: f64, vision_clip: Option<(Vec2f, f32)>, environment_effects: bool) {
		self.resx.environment.render(g, resx, &self.field, &self.objects, time, vision_clip, environment_effects);
		let mut pass = g.begin(&shade::BeginArgs {
			viewport: resx.viewport,
			color: &[resx.color()],
			depth: Some(resx.depth()),
			samples: resx.multisampling,
			..Default::default()
		});

		pass.clear(&shade::ClearArgs { depth: Some(1.0), ..Default::default() });
		draw_background(&mut pass, resx);
		self.draw_field(&mut pass, resx, camera, time, FieldPass::scene(environment_effects), vision_clip);
		self.draw_effects(&mut pass, resx, camera, time, vision_clip);
	}
	pub(crate) fn draw_field(&self, g: &mut shade::RenderPass<'_>, resx: &Resources, camera: &shade::d3::Camera, time: f64, pass: FieldPass, vision_clip: Option<(Vec2f, f32)>) {
		let shadow = pass == FieldPass::Shadow;
		let mut cv = shade::im::DrawBuilder::<render::Vertex, render::Uniform>::new();
		cv.depth_test = Some(shade::Compare::LessEqual);
		cv.cull_mode = Some(shade::CullMode::CW);
		cv.shader = Some(if shadow { resx.shader_shadowmap.as_ref() } else { resx.shader.as_ref() });
		cv.uniform.transform = camera.view_proj;
		cv.uniform.texture = resx.sprites_texture.as_ref();
		cv.uniform.shadow_map = self.shadow_map();
		cv.uniform.light_matrix = self.resx.light_matrix;
		if !shadow {
			if let Some((center, half_extent)) = vision_clip {
				cv.uniform.vision_center = center;
				cv.uniform.vision_half_extent = half_extent;
			}
			if let Some((texture, uv_scale)) = self.resx.environment.sample() {
				cv.uniform.environment_map = texture;
				cv.uniform.environment_uv_scale = uv_scale;
			}
		}
		render::draw_terrain(g, &mut cv, camera, resx, Vec2(self.field.width, self.field.height),
			|pos| self.field.get_terrain(pos), |terrain, frame| ((self.tiles)(terrain), frame), pass, time);
		render::draw_objects(&mut cv, camera, self, resx);
		cv.draw(g);
	}
	pub fn draw_effects(&self, g: &mut shade::RenderPass<'_>, resx: &Resources, camera: &shade::d3::Camera, time: f64, vision_clip: Option<(Vec2f, f32)>) {
		// Each particle effect uses at most 14 quads. Leave room for atlas effects in the 16-bit batch.
		for effects in self.effects.chunks(1000) {
			let mut cv = shade::im::DrawBuilder::<Vertex, Uniform>::new();
			cv.shader = Some(resx.shader.as_ref());
			cv.uniform.transform = camera.view_proj;
			if let Some((center, half_extent)) = vision_clip {
				cv.uniform.vision_center = center;
				cv.uniform.vision_half_extent = half_extent;
			}
			cv.blend_mode = shade::BlendMode::Alpha;
			cv.depth_test = Some(shade::Compare::LessEqual);
			cv.uniform.texture = resx.white_texture.as_ref();
			for efx in effects {
				efx.draw_particles(&mut cv, time);
			}

			cv.blend_mode = shade::BlendMode::Solid;
			cv.depth_test = Some(shade::Compare::Always);
			cv.uniform.texture = resx.effects.as_ref();
			for efx in effects {
				efx.draw(&mut cv, time);
			}
			cv.draw(g);
		}
	}
}
