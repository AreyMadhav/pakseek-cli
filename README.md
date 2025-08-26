# PakSeek (Unreal Asset Explorer) — CLI

A fast, native Rust tool to scan, list, and extract assets from Unreal Engine `.pak` and UE5 `.utoc`/`.ucas` files. Cross-platform, MIT-licensed, and ready for release.

## Features
- Scan directories for `.pak` and `.utoc` files
- List real assets inside containers (filename, type, size, path, compression)
- Extract individual assets or all assets (with filtering)
- Preserves Unreal asset directory structure on extraction
- Supports UE4/UE5 formats (scaffolded for IO Store)
- Config file support (`~/.pakseek/config.toml`)
- Logging, verbosity, and progress indication
- Output as table or JSON
- Robust error handling
- Unit tests for reliability

## Install / Build
```powershell
cargo build --release
```
Binary will be at `target/release/pakseek-cli.exe` (Windows) or `target/release/pakseek-cli` (Linux/macOS).

## Usage
```powershell
# Scan for .pak files
pakseek-cli.exe scan "C:\Path\To\Game\Content\Paks"

# List assets in a .pak or .utoc
pakseek-cli.exe list "C:\Path\To\Game.pak"

# Extract a single asset
pakseek-cli.exe extract "C:\Path\To\Game.pak" "/Game/Textures/Hero.tga" --out "C:\OutputDir"

# Extract all assets (optionally filtered)
pakseek-cli.exe extract-all "C:\Path\To\Game.pak" --out "C:\OutputDir" --filter tga,ogg
```

## Config Example
`~/.pakseek/config.toml`:
```toml
output = "table" # or "json"
filters = ["tga", "ogg"]
```

## Roadmap
- Full UE5 IO Store parsing and extraction
- Asset type detection by file signature
- Advanced filtering (path, size, glob)
- Parallel extraction and performance improvements
- More tests and CI

## License
MIT
