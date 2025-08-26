# pakseek-cli

MIT-licensed, terminal-native scanner & explorer for Unreal Engine `.pak` files. This is an MVP scaffold with future-ready hooks for real parsing/extraction.

---

## 📁 Project Layout

```
pakseek-cli/
├─ Cargo.toml
├─ LICENSE
├─ README.md
└─ src/
   ├─ main.rs
   └─ lib.rs
```

> Drop this folder into your workspace as-is, then run `cargo build --release`.

---

## Cargo.toml

```toml
[package]
name = "pakseek-cli"
version = "0.1.0"
authors = ["AreyMaalik <you@example.com>"]
edition = "2021"
description = "Terminal-native scanner & explorer for Unreal Engine .pak files (MVP)"
license = "MIT"
repository = "https://example.com/AreyMaalik/pakseek-cli"
readme = "README.md"

[dependencies]
anyhow = "1.0"
thiserror = "1.0"
clap = { version = "4.5", features = ["derive"] }
clap-verbosity-flag = "2.2"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
walkdir = "2.5"
comfy-table = "7.1"
log = "0.4"
env_logger = "0.11"
directories = "5.0"
toml = "0.8"
chrono = { version = "0.4", features = ["clock"] }

[dev-dependencies]
assert_cmd = "2.0"
predicates = "3.1"
```

---

## src/lib.rs

```rust
use std::{fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};
use log::{debug, trace, warn};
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

/// What we show to users for each asset inside a PAK (placeholder fields for MVP).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRecord {
    pub filename: String,
    pub r#type: String,
    pub size: u64,
    pub path: String,
}

/// An abstraction boundary so real PAK/UTOC parsing can slot in later.
pub trait PakIndexer {
    fn scan_dir(&self, dir: &Path) -> Result<Vec<PathBuf>>;
    fn list_assets(&self, pak_path: &Path) -> Result<Vec<AssetRecord>>;
    fn extract_asset(&self, _pak_path: &Path, _asset_path: &str, _out_dir: &Path) -> Result<()> {
        // Placeholder for future implementation
        warn!("extract_asset is a placeholder — not yet implemented");
        Ok(())
    }
}

/// MVP no-op indexer. It *does not* parse real PAKs yet.
/// - `scan_dir` discovers files ending with `.pak` (case-insensitive).
/// - `list_assets` returns a tiny mock inventory so the CLI can format output/JSON.
pub struct DummyIndexer;

impl DummyIndexer {
    pub fn new() -> Self { Self }
}

impl PakIndexer for DummyIndexer {
    fn scan_dir(&self, dir: &Path) -> Result<Vec<PathBuf>> {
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

    fn list_assets(&self, pak_path: &Path) -> Result<Vec<AssetRecord>> {
        // For now, fabricate a few entries based on the pak filename for demo/testing.
        let name = pak_path.file_name().and_then(|s| s.to_str()).unwrap_or("game.pak");
        let seed = name.len() as u64;
        let mk = |filename: &str, typ: &str, size: u64, path: &str| AssetRecord {
            filename: filename.to_string(),
            r#type: typ.to_string(),
            size,
            path: path.to_string(),
        };
        Ok(vec![
            mk("Hero.tga", "texture", 512 * seed, "/Game/Textures/Hero.tga"),
            mk("Theme.ogg", "audio", 2048 * seed, "/Game/Audio/Theme.ogg"),
            mk("Main.uasset", "uasset", 4096 * seed, "/Game/Maps/Main.uasset"),
        ])
    }
}

/// Utility to apply simple type filters (case-insensitive contains match).
pub fn apply_filters(mut items: Vec<AssetRecord>, filters: &[String]) -> Vec<AssetRecord> {
    if filters.is_empty() { return items; }
    let filters_lc: Vec<String> = filters.iter().map(|f| f.to_lowercase()).collect();
    items.retain(|rec| {
        let t = rec.r#type.to_lowercase();
        filters_lc.iter().any(|f| t.contains(f))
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
        .set_header(vec!["FILENAME", "TYPE", "SIZE (B)", "ASSET PATH"]);

    for it in items {
        table.add_row(vec![
            Cell::new(&it.filename),
            Cell::new(&it.r#type),
            Cell::new(it.size),
            Cell::new(&it.path),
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
```

---

## src/main.rs

```rust
use std::{path::PathBuf, process::ExitCode};

use anyhow::{Context, Result};
use clap::{ArgAction, Parser, Subcommand};
use clap_verbosity_flag::Verbosity;
use log::{debug, info, LevelFilter};
use pakseek_cli::*;

#[derive(Parser, Debug)]
#[command(name = "pakseek", version, about = "Scan & explore Unreal .pak files (MVP)", long_about = None)]
struct Cli {
    /// Increase output verbosity (-v, -vv)
    #[command(flatten)]
    verbose: Verbosity,

    /// Output as JSON (overrides config)
    #[arg(long, global = true)]
    json: bool,

    /// Comma-separated filters by type (e.g., texture,audio)
    #[arg(long, value_name = "KIND[,KIND]", global = true)]
    filter: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Scan a directory recursively for .pak files
    Scan {
        /// Directory to scan (e.g. ".")
        dir: PathBuf,
    },

    /// List assets in a given .pak (placeholder; real parsing to come)
    List {
        /// Path to a .pak file
        pak: PathBuf,
    },

    /// Extract a specific asset from a .pak (placeholder)
    Extract {
        /// Path to a .pak file
        pak: PathBuf,
        /// Asset path inside the pak (e.g. /Game/Textures/Hero.tga)
        asset_path: String,
        /// Output directory
        #[arg(short, long, default_value = ".")] 
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    if let Err(err) = real_main() {
        eprintln!("error: {:#}", err);
        return ExitCode::from(exit_code_from_error(&err) as u8);
    }
    ExitCode::SUCCESS
}

fn real_main() -> Result<()> {
    let cli = Cli::parse();

    // Logging / verbosity
    let mut builder = env_logger::Builder::from_default_env();
    let level = match cli.verbose.log_level_filter() {
        Some(l) => l,
        None => LevelFilter::Warn,
    };
    builder.filter_level(level).init();
    debug!("verbosity: {:?}", level);

    // Load config
    let cfg = Config::load().unwrap_or_default();
    debug!("config: {:?}", cfg);

    // Global formatting preferences
    let want_json = if cli.json { true } else { cfg.output.eq_ignore_ascii_case("json") };

    // Merge filters: CLI overrides config if provided, else use config
    let filters: Vec<String> = if let Some(f) = cli.filter.as_ref() {
        f.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
    } else {
        cfg.filters.clone()
    };

    let indexer = DummyIndexer::new();

    match cli.command {
        Commands::Scan { dir } => {
            ensure_exists_dir(&dir)?;
            let paks = indexer.scan_dir(&dir)?;
            if want_json {
                println!("{}", serde_json::to_string_pretty(&paks)?);
            } else {
                if paks.is_empty() {
                    println!("No .pak files found under {}", dir.display());
                } else {
                    println!("Found {} .pak file(s):", paks.len());
                    for p in paks { println!("- {}", p.display()); }
                }
            }
        }
        Commands::List { pak } => {
            ensure_exists_file(&pak)?;
            let mut items = indexer.list_assets(&pak)?;
            let items = apply_filters(items.drain(..).collect(), &filters);
            if want_json {
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                if items.is_empty() {
                    println!("No matching assets.");
                } else {
                    print_table(&items);
                }
            }
        }
        Commands::Extract { pak, asset_path, out } => {
            ensure_exists_file(&pak)?;
            ensure_exists_dir(&out)?;
            indexer.extract_asset(&pak, &asset_path, &out)?;
            if want_json {
                println!("{}", serde_json::json!({
                    "status": "ok",
                    "message": "extract placeholder executed",
                    "pak": pak,
                    "asset": asset_path,
                    "out": out,
                }));
            } else {
                println!("[placeholder] would extract '{}' from {} -> {}", asset_path, pak.display(), out.display());
            }
        }
    }

    Ok(())
}

fn ensure_exists_file(path: &PathBuf) -> Result<()> {
    if !path.exists() { anyhow::bail!("{} does not exist", path.display()); }
    if !path.is_file() { anyhow::bail!("{} is not a file", path.display()); }
    Ok(())
}

fn ensure_exists_dir(path: &PathBuf) -> Result<()> {
    if !path.exists() { anyhow::bail!("{} does not exist", path.display()); }
    if !path.is_dir() { anyhow::bail!("{} is not a directory", path.display()); }
    Ok(())
}
```

---

## README.md

```markdown
# PakSeek (aka Unreal Asset Explorer) — CLI MVP

A terminal-native tool to scan for Unreal `.pak` files, list their (placeholder) contents, and scaffold future extraction.

> ⚠️ **MVP note**: Real `.pak` / `.utoc` parsing is not implemented yet. The `list` and `extract` commands are wired to a `DummyIndexer` so the CLI, flags, JSON, logging, and config flow can be validated end-to-end.

## Install / Build

```bash
cargo build --release
# binary at target/release/pakseek
```

## Usage

```bash
# Help
pakseek --help

# Scan current directory for .pak files
pakseek scan .

# List (placeholder) assets from a specific pak
pakseek list /path/to/game.pak

# Filter by type, print JSON
pakseek list game.pak --filter texture --json

# Extract (placeholder)
pakseek extract game.pak /Game/Textures/Hero.tga -v
```

### Global Flags

- `-v`, `-vv` — increase log verbosity
- `--json` — output JSON instead of a table
- `--filter kind[,kind]` — filter by asset type (e.g., `texture,audio`)

### Exit Codes

- `0`: success
- `1`: bad args / validation errors
- `2`: file or directory not found
- `3`: other internal errors

## Config

Optional `~/.pakseek/config.toml`:

```toml
# "table" | "json"
output = "table"

# default filters (overridden by --filter)
filters = ["texture"]
```

## Roadmap

- Replace `DummyIndexer` with a real parser that understands UE PAK/UTOC
- Implement extraction and output directory structure
- Add caching/index database for large projects
- More filters: by path prefix, size ranges, glob patterns
- Windows/macOS/Linux release binaries and CI
```

---

## LICENSE (MIT)

```text
MIT License

Copyright (c) 2025 AreyMaalik

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
