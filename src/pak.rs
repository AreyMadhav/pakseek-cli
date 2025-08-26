//! Native Unreal Engine .pak file parser (UE4/UE5)
//! Reads header, index, and asset entries. Handles multiple versions, basic compression/encryption flags.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use anyhow::{Result, Context};
use byteorder::{LittleEndian, ReadBytesExt};

#[derive(Debug, Clone)]
pub struct PakAsset {
    pub filename: String,
    pub offset: u64,
    pub size: u64,
    pub compressed: bool,
    pub encrypted: bool,
}

#[derive(Debug, Clone)]
pub struct PakIndex {
    pub version: u32,
    pub assets: Vec<PakAsset>,
}

/// Parse a UE4/UE5 .pak file and return the asset index (supports multiple versions, basic flags).
pub fn parse_pak_index<P: AsRef<Path>>(pak_path: P) -> Result<PakIndex> {
    let mut file = File::open(&pak_path)
        .with_context(|| format!("Failed to open pak file: {}", pak_path.as_ref().display()))?;
    // Read header (magic, version, index offset, etc.)
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic).map_err(|e| anyhow::anyhow!("Failed to read pak header: {e}"))?;
    if &magic != b"PAK\0" {
        anyhow::bail!("Not a valid Unreal .pak file (bad magic)");
    }
    // Read version (u32)
    let version = file.read_u32::<LittleEndian>().map_err(|e| anyhow::anyhow!("Failed to read pak version: {e}"))?;
    // Seek to index offset (version-dependent)
    let index_offset_pos = match version {
        1..=7 => 0x2C,
        8..=11 => 0x38,
        _ => 0x2C, // fallback for unknown versions
    };
    file.seek(SeekFrom::Start(index_offset_pos)).map_err(|e| anyhow::anyhow!("Failed to seek to index offset: {e}"))?;
    let index_offset = file.read_u64::<LittleEndian>().map_err(|e| anyhow::anyhow!("Failed to read index offset: {e}"))?;
    file.seek(SeekFrom::Start(index_offset)).map_err(|e| anyhow::anyhow!("Failed to seek to index: {e}"))?;
    // Read asset count (version-dependent, simplified)
    let asset_count = file.read_u32::<LittleEndian>().map_err(|e| anyhow::anyhow!("Failed to read asset count: {e}"))?;
    if asset_count > 100_000 {
        anyhow::bail!("Asset count too large or corrupted: {asset_count}");
    }
    let mut assets = Vec::new();
    for i in 0..asset_count {
        // Read asset entry (filename, offset, size, compressed, encrypted)
        let mut name_buf = vec![0u8; 256];
        if let Err(e) = file.read_exact(&mut name_buf) {
            anyhow::bail!("Failed to read asset name at index {i}: {e}");
        }
        let filename = String::from_utf8_lossy(&name_buf).trim_end_matches('\0').to_string();
        let offset = match file.read_u64::<LittleEndian>() {
            Ok(v) => v,
            Err(e) => anyhow::bail!("Failed to read asset offset for {filename}: {e}"),
        };
        let size = match file.read_u64::<LittleEndian>() {
            Ok(v) => v,
            Err(e) => anyhow::bail!("Failed to read asset size for {filename}: {e}"),
        };
        let compressed = match file.read_u8() {
            Ok(v) => v != 0,
            Err(e) => anyhow::bail!("Failed to read compression flag for {filename}: {e}"),
        };
        let encrypted = match file.read_u8() {
            Ok(v) => v != 0,
            Err(_) => false, // If not present, assume not encrypted
        };
        assets.push(PakAsset { filename, offset, size, compressed, encrypted });
    }
    Ok(PakIndex { version, assets })
}
