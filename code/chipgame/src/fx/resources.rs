use super::*;

struct ShaderFsInterface<'a> {
	fs: &'a crate::FileSystem,
	base: &'a str,
}
impl shade::IShaderInterface for ShaderFsInterface<'_> {
	fn include_source(&mut self, name: &str) -> std::io::Result<String> {
		if name.contains("..") {
			return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
		}
		let path = if self.base.is_empty() {
			name.to_string()
		}
		else {
			format!("{}/{}", self.base, name)
		};
		self.fs.read_to_string(&path)
	}
}

fn split_shader_path(path: &str) -> (&str, &str) {
	path.rsplit_once('/').unwrap_or(("", path))
}

struct StaticShaderInterface {
	name: &'static str,
	source: &'static str,
}
impl shade::IShaderInterface for StaticShaderInterface {
	fn include_source(&mut self, name: &str) -> std::io::Result<String> {
		if name == self.name {
			Ok(self.source.to_string())
		}
		else {
			Err(std::io::Error::from(std::io::ErrorKind::NotFound))
		}
	}
}

fn compile_static_shader(g: &mut dyn shade::IGraphics, name: &'static str, source: &'static str) -> Box<dyn shade::ShaderProgram> {
	let mut interface = StaticShaderInterface { name, source };
	g.shader_compile(&mut interface, name, &[])
}

struct Crt {
	shader: Box<dyn shade::ShaderProgram>,
	target: Option<Box<dyn shade::Texture2D>>,
}

pub struct Resources {
	pub effects: Box<dyn shade::Texture2D>,
	pub white_texture: Box<dyn shade::Texture2D>,
	pub sprites_texture: Box<dyn shade::Texture2D>,
	pub sprites_atlas: shade::atlas::Atlas<chipty::SpriteId>,

	pub shader: Box<dyn shade::ShaderProgram>,
	pub shader_shadowmap: Box<dyn shade::ShaderProgram>,
	pub shader_environment: Box<dyn shade::ShaderProgram>,
	pub shader2d_pixelart: Box<dyn shade::ShaderProgram>,

	pub colorshader: Box<dyn shade::ShaderProgram>,
	pub uishader: Box<dyn shade::ShaderProgram>,
	pub menubg: Box<dyn shade::Texture2D>,
	pub menubg_scale: f32,

	pub font: shade::d2::FontResource<shade::atlas::Font>,

	/// Scene and UI resolution, including RenderScale.
	pub viewport: Bounds2i,
	pub(crate) multisampling: u8,
	pub(crate) quad: shade::d2::PostProcessQuad,
	render_scale: f32,
	color: Option<Box<dyn shade::Texture2D>>,
	depth: Option<Box<dyn shade::Texture2D>>,
	output_viewport: Bounds2i,
	crt: Option<Crt>,
}

#[track_caller]
fn load_png(
	g: &mut dyn shade::IGraphics,
	fs: &crate::FileSystem,
	path: &str,
	props: &shade::TextureProps,
) -> Result<Box<dyn shade::Texture2D>, shade::image::LoadImageError> {
	let data = fs.read(path).expect("Failed to read PNG file");
	let image = shade::image::DecodedImage::load_memory_png(data.as_slice())?;
	Ok(g.image(&props.bind(&image)))
}

impl Resources {
	pub(crate) fn color(&self) -> &dyn shade::Texture2D {
		self.color.as_deref().expect("Call Resources::resize before drawing")
	}

	pub(crate) fn depth(&self) -> &dyn shade::Texture2D {
		self.depth.as_deref().expect("Call Resources::resize before drawing")
	}

	pub fn font_size(&self) -> f32 {
		self.viewport.width().min(self.viewport.height()) as f32 * crate::menu::FONT_SIZE
	}

	pub fn load(fs: &crate::FileSystem, config: &crate::config::Config, g: &mut dyn shade::IGraphics) -> Resources {
		let mut shaders = HashMap::<String, Box<dyn shade::ShaderProgram>>::new();
		for (name, shader) in &config.shaders {
			let (base, shader_name) = split_shader_path(&shader.shader);
			let mut interface = ShaderFsInterface { fs, base };
			let shader = g.shader_compile(&mut interface, shader_name, &[]);
			shaders.insert(name.to_string(), shader);
		}
		let mut textures = HashMap::<String, Box<dyn shade::Texture2D>>::new();
		for (name, texture) in &config.textures {
			let texture = load_png(g, fs, &texture.path, &texture.props).expect("Failed to load texture");
			textures.insert(name.to_string(), texture);
		}
		let font = {
			let font_config = config.fonts.get("Default").expect("Default font is not configured");
			let font = fs.read_to_string(&font_config.meta).expect("Failed to read font meta file");
			let font: shade::msdfgen::FontDto = serde_json::from_str(&font).expect("Failed to parse font meta file");
			let font: shade::atlas::Font = font.into();
			let data = fs.read(&font_config.atlas).expect("Failed to read font atlas file");
			let image = shade::image::DecodedImage::load_memory_png(data.as_slice()).expect("Failed to decode font atlas PNG");
			let image = image.to_rgba().map_colors(|[r, g, b, a]| shade::color::Rgba8 { r, g, b, a });
			let props = shade::TextureProps {
				mip_levels: 1,
				usage: shade::TextureUsage::TEXTURE,
				filter_min: shade::TextureFilter::Linear,
				filter_mag: shade::TextureFilter::Linear,
				wrap_u: shade::TextureWrap::Edge,
				wrap_v: shade::TextureWrap::Edge,
				..Default::default()
			};
			let texture = g.image(&(&image, &props));
			let shader = compile_static_shader(g, "mtsdf.glsl", shade::shaders::MTSDF);
			shade::d2::FontResource { font, shader, texture }
		};

		let sprite_atlas = fs.read_to_string("spritesheet.json").expect("Failed to read sprite atlas metadata");
		let sprites_atlas = serde_json::from_str(&sprite_atlas).expect("Failed to parse sprite atlas metadata");
		let white_texture = g.texture2d(&shade::DefaultTexture2D::INFO, &[255; 4]);

		Resources {
			effects: textures.remove("Effects").expect("Effects texture is not configured"),
			white_texture,
			sprites_texture: textures.remove("SpriteSheet").expect("SpriteSheet texture is not configured"),
			sprites_atlas,

			shader: shaders.remove("PixelArt").expect("PixelArt shader is not configured"),
			shader_shadowmap: shaders.remove("PixelArtShadowMap").expect("PixelArtShadowMap shader is not configured"),
			shader_environment: compile_static_shader(g, "lighting.glsl", include_str!("../render/lighting.glsl")),
			shader2d_pixelart: compile_static_shader(g, "pixelart.glsl", shade::shaders::PIXELART),

			colorshader: shaders.remove("Color").expect("Color shader is not configured"),
			uishader: shaders.remove("UI").expect("UI shader is not configured"),
			menubg: textures.remove("MenuBG").expect("MenuBG texture is not configured"),
			menubg_scale: 2.0 * config.render_scale,

			font,

			viewport: Bounds2i::ZERO,
			multisampling: config.multisampling,
			quad: shade::d2::PostProcessQuad::create(g),
			render_scale: config.render_scale,
			color: None,
			depth: None,
			output_viewport: Bounds2i::ZERO,
			crt: (config.post_process == crate::config::PostProcess::Crt).then(|| Crt {
				shader: compile_static_shader(g, "post_process.crt.glsl", shade::shaders::POST_PROCESS_CRT),
				target: None,
			}),
		}
	}

	/// Set the output size in physical pixels before the first draw and after a resize.
	pub fn resize(&mut self, g: &mut dyn shade::IGraphics, width: i32, height: i32) {
		let output = Bounds2::vec(Vec2(width.max(1), height.max(1)));
		if self.output_viewport == output {
			return;
		}
		self.output_viewport = output;
		let width = ((output.width() as f32 * self.render_scale) as i32).max(1);
		let height = ((output.height() as f32 * self.render_scale) as i32).max(1);
		self.viewport = Bounds2::vec(Vec2(width, height));

		let color_info = shade::Texture2DInfo {
			width,
			height,
			format: shade::TextureFormat::SRGBA8,
			props: shade::TextureProps {
				usage: shade::TextureUsage!(SAMPLED | COLOR_TARGET),
				..Default::default()
			}
		};
		g.texture2d_ensure(&mut self.color, &color_info);
		g.texture2d_ensure(&mut self.depth, &shade::Texture2DInfo {
			width,
			height,
			format: shade::TextureFormat::Depth24,
			props: shade::TextureProps {
				usage: shade::TextureUsage!(SAMPLED | DEPTH_STENCIL_TARGET),
				filter_min: shade::TextureFilter::Nearest,
				filter_mag: shade::TextureFilter::Nearest,
				..Default::default()
			}
		});
		if let Some(crt) = &mut self.crt {
			// CRT scanlines are evaluated at presentation resolution.
			g.texture2d_ensure(&mut crt.target, &shade::Texture2DInfo {
				width: output.width(),
				height: output.height(),
				..color_info
			});
		}
	}

	pub fn present(&self, g: &mut dyn shade::IGraphics, time: f64) {
		let mut texture = self.color();
		if let Some(crt) = &self.crt {
			let target = crt.target.as_deref().unwrap();
			let mut pass = g.begin(&shade::BeginArgs {
				viewport: self.output_viewport,
				color: &[target],
				..Default::default()
			});
			self.quad.draw(&mut pass, &*crt.shader, shade::BlendMode::Solid, &[
				&shade::shaders::PostProcessCrtUniforms {
					texture,
					scanline_count: self.viewport.height() as f32 * 0.25,
					rgb_shift: 0.0,
					time: time as f32,
					..Default::default()
				}
			]);
			pass.end();
			texture = target;
		}
		g.present(texture, self.output_viewport);
	}
}
