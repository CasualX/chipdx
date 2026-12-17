use super::*;

#[derive(Default)]
pub struct LevelSet {
	pub name: String,
	pub title: String,
	pub about: Option<String>,
	pub splash: Option<Vec<u8>>,
	pub unlock_all_levels: bool,
	pub levels: Vec<chipty::LevelDto>,
}
impl LevelSet {
	pub fn get_level_number(&self, name: &str) -> Option<i32> {
		self.levels.iter().position(|level| level.name == name).map(|i| i as i32 + 1)
	}
	pub fn get_level_index(&self, name: &str) -> Option<usize> {
		self.levels.iter().position(|level| level.name == name)
	}
}

pub struct LevelSets {
	pub selected: i32,
	pub collection: Vec<LevelSet>,
}
impl Default for LevelSets {
	fn default() -> Self {
		Self {
			selected: -1,
			collection: Vec::new(),
		}
	}
}
impl LevelSets {
	pub fn current(&self) -> &LevelSet {
		&self.collection[self.selected as usize]
	}
	pub fn load(&mut self) {
		load_levelsets(path::Path::new("levelsets"), &mut self.collection);
		self.collection.sort_by(|a, b| a.name.cmp(&b.name));
	}
}

fn load_levelsets(root: &path::Path, sets: &mut Vec<LevelSet>) {
	let dir = match fs::read_dir(root) {
		Ok(dir) => dir,
		Err(err) => {
			eprintln!("Error reading {}: {}", root.display(), err);
			return;
		}
	};
	for entry in dir {
		match entry {
			Ok(entry) => {
				let path = entry.path();
				if path.is_dir() {
					if path.join("index.json").is_file() {
						let name = entry.file_name().to_string_lossy().into_owned();
						load_levelset(&FileSystem::StdFs(path), name, sets);
					}
					// Skip version control, public downloads and other marked working directories.
					else if !path.is_symlink() && entry.file_name() != ".git" && !path.join(".levelsets-ignore").exists() {
						load_levelsets(&path, sets);
					}
				}
				else if path.is_file() {
					let Some(ext) = path.extension() else { continue; };
					// Only an unpacked levelset takes precedence over a same-named pack.
					if path.with_extension("").join("index.json").is_file() {
						continue;
					}
					if ext == "paks" {
						let key_name = format!("chipgame_{}", path.file_stem().unwrap().to_string_lossy());
						let key = match std::env::var(key_name) {
							Ok(val) => {
								match paks::parse_key(&val) {
								Ok(key) => key,
								Err(err) => {
									eprintln!("Invalid key: {err}: {}", path.display());
									continue;
								}
							}},
							Err(_) => paks::Key::default(),
						};
						match paks::FileReader::open(&path, &key) {
							Ok(paks) => {
								let fs = FileSystem::Paks(paks, key);
								let name = path.file_stem().unwrap().to_string_lossy().into_owned();
								load_levelset(&fs, name, sets);
							},
							Err(err) => {
								eprintln!("Error reading {}: {}", path.display(), err);
							}
						};
					}
					else if ext == "dat" {
						load_dat(&path, sets);
					}
				}
			}
			Err(err) => {
				eprintln!("Error reading set: {}", err);
			}
		}
	}
}

pub fn load_levelset(fs: &FileSystem, name: String, sets: &mut Vec<LevelSet>) {
	match read_levelset_index(fs) {
		Ok(index) => sets.push(levelset_from_dto(Some(fs), index, name)),
		Err(err) => eprintln!("Error loading levelset {name}: {err}"),
	}
}

pub fn read_levelset_index(fs: &FileSystem) -> io::Result<chipty::LevelSetDto> {
	let index = fs.read_compressed("index.json")?;
	Ok(serde_json::from_slice(&index)?)
}

pub fn levelset_from_dto(fs: Option<&FileSystem>, index: chipty::LevelSetDto, name: String) -> LevelSet {
	let mut levels = Vec::new();
	for level_ref in index.levels {
		let level = match level_ref {
			chipty::LevelRef::Direct(level) => level,
			chipty::LevelRef::Indirect(level_path) => {
				let Some(fs) = fs else { continue; };
				let content = match fs.read_to_string(&level_path) {
					Ok(data) => data,
					Err(err) => {
						eprintln!("Error reading {level_path}: {err}");
						continue;
					}
				};
				match serde_json::from_str(&content) {
					Ok(level) => level,
					Err(err) => {
						eprintln!("Error parsing level at {level_path}: {err}");
						continue;
					}
				}
			}
		};
		levels.push(level);
	}

	let splash = index.splash.and_then(|s| fs?.read(&s).ok());

	let title = index.title;
	let about = index.about.map(|lines| lines.join("\n"));
	let unlock_all_levels = index.unlock_all_levels;
	LevelSet { name, title, about, splash, unlock_all_levels, levels }
}

fn load_dat(path: &path::PathBuf, sets: &mut Vec<LevelSet>) {
	let opts = chipdat::Options {
		encoding: chipdat::Encoding::Windows1252,
	};
	let dat = match chipdat::read(path, &opts) {
		Ok(dat) => dat,
		Err(err) => {
			eprintln!("Error reading {}: {:?}", path.display(), err);
			return;
		}
	};

	let title = path.file_stem().map(|s| String::from_utf8_lossy(s.as_encoded_bytes()).into_owned()).unwrap_or(String::new());

	let index = chipdat::convert(&dat, title.clone());

	sets.push(levelset_from_dto(None, index, title));
}
