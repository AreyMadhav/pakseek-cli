use std::{fs, path::{Path, PathBuf}};
mod pak;
pub use pak::*;
mod io_store;

use anyhow::{Context, Result};
use log::{debug, trace};
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

/// Top-level config loaded from ~/.pakseek/config.toml if present.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Default output: "table" | "json"
    #[serde(default = "default_output")]
    pub output: String,

    /// Optional default filters, e.g. ["texture", "audio"]
    #[serde(default)]
    pub filters: Vec<String>,
}

fn default_output() -> String { "table".to_string() }

impl Config {
    pub fn load() -> Result<Self> {
        let dirs = directories::UserDirs::new();
        if let Some(ud) = dirs {
            let cfg_path = ud.home_dir().join(".pakseek").join("config.toml");
            if cfg_path.exists() {
                let raw = fs::read_to_string(&cfg_path)
                    .with_context(|| format!("reading config: {}", cfg_path.display()))?;
                let cfg: Config = toml::from_str(&raw)
                    .with_context(|| format!("parsing toml: {}", cfg_path.display()))?;
                debug!("loaded config from {}", cfg_path.display());
                return Ok(cfg);
            }
        }
        Ok(Config::default())
    }
}

/// What we show to users for each asset inside a PAK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRecord {
    pub filename: String,
    pub size: u64,
    pub path: String,
    pub compressed: bool,
    pub asset_type: String,
}

/// Real indexer using pak.rs for native parsing.
pub struct PakIndexerImpl;

impl PakIndexerImpl {
    pub fn new() -> Self { Self }
}

impl PakIndexerImpl {
    pub fn scan_dir(&self, dir: &Path) -> Result<Vec<PathBuf>> {
        let mut paks = vec![];
        for entry in WalkDir::new(dir).follow_links(true).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                    if ext.eq_ignore_ascii_case("pak") {
                        trace!("found pak: {}", path.display());
                        paks.push(path.to_path_buf());
                    }
                }
            }
        }
        Ok(paks)
    }

    pub fn list_assets(&self, pak_path: &Path) -> Result<Vec<AssetRecord>> {
        let ext = pak_path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if ext == "utoc" {
            let index = io_store::parse_utoc_index(pak_path)?;
            let mut assets = Vec::new();
            for asset in index.assets {
                let asset_type = asset.filename.split('.').last().unwrap_or("").to_lowercase();
                assets.push(AssetRecord {
                    filename: asset.filename.clone(),
                    size: asset.size,
                    path: asset.filename.clone(),
                    compressed: false,
                    asset_type,
                });
            }
            Ok(assets)
        } else {
            let index = pak::parse_pak_index(pak_path)?;
            let mut assets = Vec::new();
            for asset in index.assets {
                let asset_type = asset.filename.split('.').last().unwrap_or("").to_lowercase();
                assets.push(AssetRecord {
                    filename: asset.filename.clone(),
                    size: asset.size,
                    path: asset.filename.clone(),
                    compressed: asset.compressed,
                    asset_type,
                });
            }
            Ok(assets)
        }
    }
    /// Extract all assets (optionally filtered by type) from a pak/utoc to out_dir, preserving structure.
    pub fn extract_all(&self, pak_path: &Path, out_dir: &Path, filters: &[String]) -> Result<()> {
        let assets = self.list_assets(pak_path)?;
        let filtered = apply_filters(assets, filters);
        let total = filtered.len();
        for (i, asset) in filtered.iter().enumerate() {
            let asset_dir = out_dir.join(asset.path.replace('/', std::path::MAIN_SEPARATOR.to_string().as_str()));
            let parent = asset_dir.parent().unwrap_or(out_dir);
            std::fs::create_dir_all(parent)?;
            log::info!("Extracting {}/{}: {}", i + 1, total, asset.filename);
            println!("Extracting {}/{}: {}", i + 1, total, asset.filename);
            self.extract_asset(pak_path, &asset.filename, parent)?;
        }
        Ok(())
    }

    pub fn extract_asset(&self, pak_path: &Path, asset_path: &str, out_dir: &Path) -> Result<()> {
    use std::fs::{File, create_dir_all};
    use std::io::{Seek, SeekFrom, Write, Read};
        let index = pak::parse_pak_index(pak_path)?;
        let asset = index.assets.iter().find(|a| a.filename == asset_path)
            .ok_or_else(|| anyhow::anyhow!("Asset not found: {}", asset_path))?;
        let mut pak_file = File::open(pak_path)?;
        pak_file.seek(SeekFrom::Start(asset.offset))?;
        let mut buf = vec![0u8; asset.size as usize];
        pak_file.read_exact(&mut buf)?;
        // Create output directory if needed
        create_dir_all(out_dir)?;
        let out_path = out_dir.join(asset.filename.replace('/', std::path::MAIN_SEPARATOR.to_string().as_str()));
        let mut out_file = File::create(&out_path)?;
        out_file.write_all(&buf)?;
        Ok(())
    }
}

/// Utility to apply simple type filters (case-insensitive contains match).
pub fn apply_filters(mut items: Vec<AssetRecord>, filters: &[String]) -> Vec<AssetRecord> {
    if filters.is_empty() { return items; }
    let filters_lc: Vec<String> = filters.iter().map(|f| f.to_lowercase()).collect();
    items.retain(|rec| {
        let ext = rec.filename.split('.').last().unwrap_or("").to_lowercase();
        filters_lc.iter().any(|f| ext.contains(f))
    });
    items
}

/// Render as a table for the terminal.
pub fn print_table(items: &[AssetRecord]) {
    use comfy_table::{Table, presets::UTF8_FULL, modifiers::UTF8_ROUND_CORNERS, Cell};

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(vec!["FILENAME", "EXT", "SIZE (B)", "ASSET PATH", "COMPRESSED"]);

    for it in items {
        let ext = it.filename.split('.').last().unwrap_or("");
        table.add_row(vec![
            Cell::new(&it.filename),
            Cell::new(ext),
            Cell::new(it.size),
            Cell::new(&it.path),
            Cell::new(if it.compressed { "yes" } else { "no" }),
        ]);
    }

    println!("{}", table);
}

/// Map common error situations to exit codes.
/// 1 = bad args; 2 = file/dir not found; 3 = other failures
pub fn exit_code_from_error(err: &anyhow::Error) -> i32 {
    let msg = format!("{}", err);
    if msg.contains("No such file") || msg.contains("not found") || msg.contains("does not exist") {
        2
    } else {
        3
    }
}
