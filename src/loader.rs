use crate::parser::{parse_jem, parse_jpm, JemModel, JpmModel};
use std::collections::HashMap;
use std::fmt;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    Zip(zip::result::ZipError),
    Json { file: String, source: serde_json::Error },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::Zip(e) => write!(f, "zip error: {e}"),
            Self::Json { file, source } => write!(f, "json error in {file}: {source}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<zip::result::ZipError> for LoadError {
    fn from(e: zip::result::ZipError) -> Self {
        Self::Zip(e)
    }
}

#[derive(Debug, Clone, Default)]
pub struct CemPack {
    pub pack_name: String,
    pub models: HashMap<String, JemModel>,
    pub jpms: HashMap<String, JpmModel>,
}

const CEM_PREFIXES: [&str; 2] = [
    "assets/minecraft/optifine/cem/",
    "assets/minecraft/emf/cem/",
];

fn cem_relative_name(entry_name: &str) -> Option<&str> {
    CEM_PREFIXES.iter().find_map(|p| entry_name.strip_prefix(p))
}

pub fn load_pack_from_zip(path: &Path) -> Result<CemPack, LoadError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut jpm_sources: Vec<(String, String)> = Vec::new();
    let mut jem_sources: Vec<(String, String)> = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().to_string();
        let Some(rel) = cem_relative_name(&name) else {
            continue;
        };
        if rel.ends_with(".jpm") {
            let mut buf = String::new();
            entry.read_to_string(&mut buf)?;
            jpm_sources.push((rel.to_string(), buf));
        } else if rel.ends_with(".jem") {
            let stem = rel.strip_suffix(".jem").unwrap_or(rel).to_string();
            let mut buf = String::new();
            entry.read_to_string(&mut buf)?;
            jem_sources.push((stem, buf));
        }
    }

    let mut jpms = HashMap::with_capacity(jpm_sources.len());
    for (rel, src) in jpm_sources {
        let jpm = parse_jpm(&src).map_err(|source| LoadError::Json {
            file: rel.clone(),
            source,
        })?;
        jpms.insert(rel, jpm);
    }

    let mut models = HashMap::with_capacity(jem_sources.len());
    for (stem, src) in jem_sources {
        let mut jem = parse_jem(&src).map_err(|source| LoadError::Json {
            file: format!("{stem}.jem"),
            source,
        })?;
        jem.resolve_jpms(|name| jpms.get(name));
        models.insert(stem, jem);
    }

    let pack_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown.zip")
        .to_string();

    Ok(CemPack {
        pack_name,
        models,
        jpms,
    })
}

pub fn scan_resourcepacks_dir(dir: &Path) -> Vec<Result<CemPack, (PathBuf, LoadError)>> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut results = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("zip") {
            match load_pack_from_zip(&path) {
                Ok(pack) => results.push(Ok(pack)),
                Err(err) => results.push(Err((path, err))),
            }
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_real_fa_player_zip_if_present() {
        let path = Path::new("/home/kuro/.local/share/horizon/resourcepacks/FA+Player-v1.1.zip");
        if !path.exists() {
            return;
        }
        let pack = load_pack_from_zip(path).expect("load FA+Player-v1.1.zip");
        let player = pack.models.get("player").expect("player.jem present");
        let tree = player.bone_tree_lines();
        let keys = player.animation_keys();

        println!("Bone tree ({} nodes):\n{}", tree.len(), tree.join("\n"));
        println!("Animation keys ({} total): {:?}", keys.len(), &keys[..keys.len().min(20)]);

        assert!(!tree.is_empty());
        assert!(!keys.is_empty());
        assert!(pack.jpms.contains_key("a_player_variables.jpm"));
    }
}
