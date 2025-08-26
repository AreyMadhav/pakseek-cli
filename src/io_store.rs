//! Unreal Engine 5 IO Store parser (utoc/ucas)
//! Scaffolding for future real parsing and extraction.

use std::path::Path;
use anyhow::Result;

#[derive(Debug, Clone)]
pub struct IoStoreAsset {
    pub filename: String,
    pub size: u64,
    pub offset: u64,
}

#[derive(Debug, Clone)]
pub struct IoStoreIndex {
    pub assets: Vec<IoStoreAsset>,
}

/// Detect and parse a .utoc file (scaffold only)
pub fn parse_utoc_index<P: AsRef<Path>>(_utoc_path: P) -> Result<IoStoreIndex> {
    // TODO: Implement real parsing for UE5 IO Store
    Ok(IoStoreIndex { assets: vec![] })
}
