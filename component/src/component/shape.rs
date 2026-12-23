//! What makes a volume's density.

use super::*;

use engine_fs::virtual_fs;
use helio_pass_neural_fog::presets::VolumeKind;
use helio_pass_neural_fog::shapes::{ShapeFiles, ShapeSource};
use std::path::PathBuf;

impl DensityPreset {
    fn kind(self) -> VolumeKind {
        match self {
            Self::Plume => VolumeKind::Plume,
            Self::Shells => VolumeKind::Shells,
            Self::Nebula => VolumeKind::Nebula,
            Self::Blocks => VolumeKind::Blocks,
            Self::Clouds => VolumeKind::Clouds,
            Self::Smoke => VolumeKind::Smoke,
            Self::Sheets => VolumeKind::Sheets,
            Self::Blobs => VolumeKind::Blobs,
            Self::Cumulus => VolumeKind::Cumulus,
            Self::Stratus => VolumeKind::Stratus,
            Self::Cirrus => VolumeKind::Cirrus,
            Self::Mist => VolumeKind::Mist,
            Self::Column => VolumeKind::Column,
            Self::Ring => VolumeKind::Ring,
        }
    }
}

impl NeuralFogVolumeComponent {
    /// What makes this volume's density; `None` with no file chosen or a
    /// simulated volume (its density comes from the simulation).
    pub fn shape_source(&self) -> Option<ShapeSource> {
        match self.density_source {
            DensitySource::Preset => Some(ShapeSource::Preset {
                kind: self.preset.kind(),
                seed: self.seed.max(0) as u32,
            }),
            DensitySource::Simulated => None,
            DensitySource::VolumeFile => {
                let file = self.volume_asset.trim();
                if file.is_empty() {
                    return None;
                }
                let path = PathBuf::from(file);
                let path = match engine_state::get_project_path() {
                    Some(root) if path.is_relative() => PathBuf::from(root).join(path),
                    _ => path,
                };
                Some(ShapeSource::File {
                    path,
                    index: self.volume_index.max(0) as u32,
                    files: PROJECT_FILES,
                })
            }
        }
    }
}

/// `.vol` files come through the engine's file layer, so those of a remote
/// project load too.
const PROJECT_FILES: ShapeFiles = ShapeFiles {
    read: |path| virtual_fs::read_file(path).map_err(|e| format!("{}: {e}", path.display())),
    modified: |path| {
        let meta = virtual_fs::metadata(path).ok()?;
        meta.modified_ns
            .or_else(|| meta.modified.map(|s| u128::from(s) * 1_000_000_000))
    },
};
