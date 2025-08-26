use rustyline::history::DefaultHistory;
use std::{path::PathBuf, process::ExitCode};

/// Prints the static PakSeek ASCII art logo.
fn print_ascii_logo() {
        println!(r#" 
╔═════════════════════════════════════════════════════════════════════════════════╗
║ ▄▄▄▄▄▄▄▄▄▄▄  ▄▄▄▄▄▄▄▄▄▄▄  ▄    ▄  ▄▄▄▄▄▄▄▄▄▄▄  ▄▄▄▄▄▄▄▄▄▄▄  ▄▄▄▄▄▄▄▄▄▄▄  ▄    ▄ ║
║▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░▌  ▐░▌▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░▌  ▐░▌║
║▐░█▀▀▀▀▀▀▀█░▌▐░█▀▀▀▀▀▀▀█░▌▐░▌ ▐░▌ ▐░█▀▀▀▀▀▀▀▀▀ ▐░█▀▀▀▀▀▀▀▀▀ ▐░█▀▀▀▀▀▀▀▀▀ ▐░▌ ▐░▌ ║
║▐░▌       ▐░▌▐░▌       ▐░▌▐░▌▐░▌  ▐░▌          ▐░▌          ▐░▌          ▐░▌▐░▌  ║
║▐░█▄▄▄▄▄▄▄█░▌▐░█▄▄▄▄▄▄▄█░▌▐░▌░▌   ▐░█▄▄▄▄▄▄▄▄▄ ▐░█▄▄▄▄▄▄▄▄▄ ▐░█▄▄▄▄▄▄▄▄▄ ▐░▌░▌   ║
║▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░░▌    ▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░░▌    ║
║▐░█▀▀▀▀▀▀▀▀▀ ▐░█▀▀▀▀▀▀▀█░▌▐░▌░▌    ▀▀▀▀▀▀▀▀▀█░▌▐░█▀▀▀▀▀▀▀▀▀ ▐░█▀▀▀▀▀▀▀▀▀ ▐░▌░▌   ║
║▐░▌          ▐░▌       ▐░▌▐░▌▐░▌            ▐░▌▐░▌          ▐░▌          ▐░▌▐░▌  ║
║▐░▌          ▐░▌       ▐░▌▐░▌ ▐░▌  ▄▄▄▄▄▄▄▄▄█░▌▐░█▄▄▄▄▄▄▄▄▄ ▐░█▄▄▄▄▄▄▄▄▄ ▐░▌ ▐░▌ ║
║▐░▌          ▐░▌       ▐░▌▐░▌  ▐░▌▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░░░░░░░░░░░▌▐░▌  ▐░▌║
║ ▀            ▀         ▀  ▀    ▀  ▀▀▀▀▀▀▀▀▀▀▀  ▀▀▀▀▀▀▀▀▀▀▀  ▀▀▀▀▀▀▀▀▀▀▀  ▀    ▀ ║
╚═════════════════════════════════════════════════════════════════════════════════╝
- Unreal Engine Asset Explorer

- @AreyMadhav
"#);
}
use anyhow::Result;
use clap::{Parser, Subcommand};
use clap_verbosity_flag::Verbosity;
use log::debug;
use pakseek_cli::*;
use comfy_table::{Table, presets::UTF8_FULL, modifiers::UTF8_ROUND_CORNERS, Cell};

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

    /// Extract all assets (optionally filtered) from a pak/utoc
    ExtractAll {
        /// Path to a .pak or .utoc file
        pak: PathBuf,
        /// Output directory
        #[arg(short, long, default_value = ".")]
        out: PathBuf,
        /// Comma-separated filters by type (e.g., texture,audio)
        #[arg(long, value_name = "KIND[,KIND]")]
        filter: Option<String>,
    },
}

fn main() -> ExitCode {
    print_ascii_logo();
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 1 {
        // No args: start REPL
        if let Err(err) = repl_main() {
            eprintln!("error: {:#}", err);
            return ExitCode::from(exit_code_from_error(&err) as u8);
        }
        ExitCode::SUCCESS
    } else {
        // CLI mode
        if let Err(err) = real_main() {
            eprintln!("error: {:#}", err);
            return ExitCode::from(exit_code_from_error(&err) as u8);
        }
        ExitCode::SUCCESS
    }
}

/// Professional REPL interactive loop for PakSeek
fn repl_main() -> anyhow::Result<()> {
    use rustyline::{Editor, error::ReadlineError};
    print_ascii_logo();
    println!("PakSeek Interactive Shell — type 'help' for commands, 'exit' to quit.");
    let mut rl = Editor::<(), DefaultHistory>::new()?;
    let mut state = ReplState::default();
    loop {
        let prompt = format!("pakseek:{}> ", state.prompt());
        match rl.readline(&prompt) {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() { continue; }
                rl.add_history_entry(line);
                match handle_repl_command(line, &mut state) {
                    Ok(ReplAction::Continue) => {}
                    Ok(ReplAction::Exit) => break,
                    Ok(ReplAction::Error(msg)) => println!("error: {}", msg),
                    Err(e) => println!("error: {:#}", e),
                }
            }
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => {
                println!("Exiting PakSeek shell.");
                break;
            }
            Err(err) => {
                println!("error: {:#}", err);
                break;
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct ReplState {
    cwd: PathBuf,
    scanned_paks: Vec<PathBuf>,
    selected_pak: Option<PathBuf>,
    filters: Vec<String>,
}

impl ReplState {
    fn prompt(&self) -> String {
        if let Some(pak) = &self.selected_pak {
            format!("{} [{}]", self.cwd.display(), pak.file_name().unwrap_or_default().to_string_lossy())
        } else {
            format!("{}", self.cwd.display())
        }
    }
}

enum ReplAction {
    Continue,
    Exit,
    Error(String),
}

/// Handle a single REPL command
fn handle_repl_command(line: &str, state: &mut ReplState) -> anyhow::Result<ReplAction> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.is_empty() { return Ok(ReplAction::Continue); }
    match tokens[0] {
        "exit" | "quit" => Ok(ReplAction::Exit),
        "help" => {
            println!("PakSeek Interactive Commands:");
            println!("  scan <dir>         — Scan for .pak/.utoc files in directory");
            println!("  ls                 — List scanned .pak/.utoc files");
            println!("  cd <pak>           — Select a pak/utoc file for browsing");
            println!("  list [filter]      — List assets in selected pak, optionally filtered");
            println!("  extract <asset>    — Extract asset from selected pak");
            println!("  extract-all        — Extract all assets from selected pak");
            println!("  set filter <types> — Set asset type filters (comma-separated)");
            println!("  pwd                — Show current working directory");
            println!("  clear              — Clear screen");
            println!("  exit, quit         — Exit shell");
            Ok(ReplAction::Continue)
        }
        "scan" => {
            let dir = if tokens.len() > 1 { PathBuf::from(tokens[1]) } else { std::env::current_dir()? };
            let indexer = PakIndexerImpl::new();
            let paks = indexer.scan_dir(&dir)?;
            state.cwd = dir.clone();
            state.scanned_paks = paks.clone();
            println!("Found {} pak/utoc file(s):", paks.len());
            for (i, p) in paks.iter().enumerate() {
                println!("  [{}] {}", i, p.display());
            }
            Ok(ReplAction::Continue)
        }
        "ls" => {
            if state.scanned_paks.is_empty() {
                println!("No scanned pak/utoc files. Use 'scan <dir>' first.");
            } else {
                for (i, p) in state.scanned_paks.iter().enumerate() {
                    println!("  [{}] {}", i, p.display());
                }
            }
            Ok(ReplAction::Continue)
        }
        "cd" => {
            if tokens.len() < 2 {
                return Ok(ReplAction::Error("Usage: cd <pak-index-or-path>".to_string()));
            }
            let arg = tokens[1];
            let pak = if let Ok(idx) = arg.parse::<usize>() {
                state.scanned_paks.get(idx).cloned()
            } else {
                Some(PathBuf::from(arg))
            };
            if let Some(pak) = pak {
                state.selected_pak = Some(pak);
                println!("Selected pak: {}", state.selected_pak.as_ref().unwrap().display());
            } else {
                return Ok(ReplAction::Error("Pak not found.".to_string()));
            }
            Ok(ReplAction::Continue)
        }
        "list" => {
            if state.selected_pak.is_none() {
                return Ok(ReplAction::Error("No pak selected. Use 'cd <pak>' first.".to_string()));
            }
            let indexer = PakIndexerImpl::new();
            let pak = state.selected_pak.as_ref().unwrap();
            let mut assets = indexer.list_assets(pak)?;
            let filters: Vec<String> = if tokens.len() > 1 {
                tokens[1].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
            } else {
                state.filters.clone()
            };
            let assets = apply_filters(assets.drain(..).collect(), &filters);
            if assets.is_empty() {
                println!("No matching assets.");
            } else {
                let mut table = Table::new();
                table.load_preset(UTF8_FULL).apply_modifier(UTF8_ROUND_CORNERS)
                    .set_header(vec!["FILENAME", "TYPE", "SIZE (B)", "ASSET PATH", "COMPRESSED"]);
                for it in assets {
                    table.add_row(vec![
                        Cell::new(&it.filename),
                        Cell::new(&it.asset_type),
                        Cell::new(it.size),
                        Cell::new(&it.path),
                        Cell::new(if it.compressed { "yes" } else { "no" }),
                    ]);
                }
                println!("{}", table);
            }
            Ok(ReplAction::Continue)
        }
        "extract" => {
            if state.selected_pak.is_none() {
                return Ok(ReplAction::Error("No pak selected. Use 'cd <pak>' first.".to_string()));
            }
            if tokens.len() < 2 {
                return Ok(ReplAction::Error("Usage: extract <asset-path>".to_string()));
            }
            let indexer = PakIndexerImpl::new();
            let pak = state.selected_pak.as_ref().unwrap();
            let asset_path = tokens[1];
            let out_dir = std::env::current_dir()?;
            indexer.extract_asset(pak, asset_path, &out_dir)?;
            println!("Extracted '{}' from {} -> {}", asset_path, pak.display(), out_dir.display());
            Ok(ReplAction::Continue)
        }
        "extract-all" => {
            if state.selected_pak.is_none() {
                return Ok(ReplAction::Error("No pak selected. Use 'cd <pak>' first.".to_string()));
            }
            let indexer = PakIndexerImpl::new();
            let pak = state.selected_pak.as_ref().unwrap();
            let out_dir = std::env::current_dir()?;
            indexer.extract_all(pak, &out_dir, &state.filters)?;
            println!("Extracted all assets from {} -> {}", pak.display(), out_dir.display());
            Ok(ReplAction::Continue)
        }
        "set" => {
            if tokens.len() >= 3 && tokens[1] == "filter" {
                state.filters = tokens[2].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                println!("Set filters: {:?}", state.filters);
            } else {
                println!("Usage: set filter <types>");
            }
            Ok(ReplAction::Continue)
        }
        "pwd" => {
            println!("Current directory: {}", std::env::current_dir()?.display());
            Ok(ReplAction::Continue)
        }
        "clear" => {
            // Clear screen (cross-platform)
            print!("{}[2J{}[1;1H", 27 as char, 27 as char);
            Ok(ReplAction::Continue)
        }
        _ => {
            println!("Unknown command: {}. Type 'help' for a list of commands.", tokens[0]);
            Ok(ReplAction::Continue)
        }
    }
}

fn real_main() -> Result<()> {
    let cli = Cli::parse();

    // Logging / verbosity
    let mut builder = env_logger::Builder::from_default_env();
    let level = cli.verbose.log_level_filter();
    builder.filter_level(level).init();
    debug!("verbosity: {:?}", level);

    // Load config
    let cfg = Config::load().unwrap_or_default();
    debug!("config: {:?}", cfg);

    // Global formatting preferences
    let want_json = if cli.json { true } else { cfg.output.eq_ignore_ascii_case("json") };

    let indexer = PakIndexerImpl::new();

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
            let filters: Vec<String> = if let Some(f) = cli.filter.as_ref() {
                f.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
            } else {
                cfg.filters.clone()
            };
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
                    "message": "extract executed",
                    "pak": pak,
                    "asset": asset_path,
                    "out": out,
                }));
            } else {
                println!("Extracted '{}' from {} -> {}", asset_path, pak.display(), out.display());
            }
        }
        Commands::ExtractAll { pak, out, filter } => {
            ensure_exists_file(&pak)?;
            ensure_exists_dir(&out)?;
            let filters: Vec<String> = if let Some(f) = filter.as_ref() {
                f.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
            } else {
                cfg.filters.clone()
            };
            indexer.extract_all(&pak, &out, &filters)?;
            println!("Extracted all assets{} from {} -> {}", if filters.is_empty() { "" } else { " (filtered)" }, pak.display(), out.display());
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