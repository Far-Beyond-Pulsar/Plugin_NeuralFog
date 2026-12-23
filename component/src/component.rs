//! The neural fog volume authoring.

#[cfg(feature = "gpu")]
mod shape;

use engine_class_derive::{engine_class, world_component};
use pulsar_reflection::Reflectable;
use serde::{Deserialize, Serialize};

/// Where a volume's density comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Reflectable)]
pub enum DensitySource {
    /// One of the families the network was trained on.
    #[default]
    Preset,
    /// A `.vol` file (`NVVOL001`) in the project.
    VolumeFile,
    /// Simulated: a density grid that advects with the wind and turbulence
    /// and is displaced around colliders flagged for fluids (`helio_frame_api::collision`).
    Simulated,
}

/// The density families: the first eight are the ones the network was trained on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Reflectable)]
pub enum DensityPreset {
    Plume,
    Shells,
    Nebula,
    Blocks,
    #[default]
    Clouds,
    Smoke,
    Sheets,
    Blobs,
    Cumulus,
    Stratus,
    Cirrus,
    Mist,
    Column,
    Ring,
}

#[engine_class(category = "Rendering", clone, debug, serialize, deserialize)]
#[category("Medium", category_color = "#D18F6F")]
#[category("Density", category_color = "#8F8FD1")]
#[category("Volume", category_color = "#8F8F8F")]
#[serde(default)]
pub struct NeuralFogVolumeComponent {
    #[property(category = "Medium")]
    pub enabled: bool,
    /// Extinction per metre where the density is highest.
    #[property(min = 0.0, max = 50.0, step = 0.01, category = "Medium")]
    pub density: f32,
    /// Fraction of extinction that scatters, per colour channel.
    #[property(category = "Medium")]
    pub albedo: [f32; 3],
    /// Scene-linear radiance emitted per metre.
    #[property(category = "Medium")]
    pub emission: [f32; 3],
    #[property(min = -0.85, max = 0.85, step = 0.01, category = "Medium")]
    pub anisotropy: f32,
    /// Strength of the network's multiple scattering (1: as trained, 0: off).
    #[property(min = 0.0, max = 4.0, step = 0.05, category = "Medium")]
    pub multiple_scattering: f32,
    #[property(min = 0.0, max = 20.0, step = 0.05, category = "Medium")]
    pub light_intensity: f32,
    #[property(category = "Density")]
    pub density_source: DensitySource,
    #[property(category = "Density")]
    pub preset: DensityPreset,
    #[property(min = 0, max = 100000, category = "Density")]
    pub seed: i32,
    /// The `.vol` file, relative to the project.
    #[property(category = "Density")]
    pub volume_asset: String,
    /// Which volume of the file.
    #[property(min = 0, max = 255, category = "Density")]
    pub volume_index: i32,
    /// Full local extent in metres, before the owner's scale.
    #[property(category = "Volume")]
    pub size: [f32; 3],
    /// Fade toward the box's sides, as a fraction of its half extent.
    #[property(min = 0.0, max = 1.0, step = 0.01, category = "Volume")]
    pub edge_fade: f32,
}

impl Default for NeuralFogVolumeComponent {
    fn default() -> Self {
        Self {
            enabled: true,
            density: 0.6,
            albedo: [0.9, 0.9, 0.9],
            emission: [0.0; 3],
            anisotropy: 0.4,
            multiple_scattering: 1.0,
            light_intensity: 1.0,
            density_source: DensitySource::Preset,
            preset: DensityPreset::Clouds,
            seed: 1,
            volume_asset: String::new(),
            volume_index: 0,
            size: [10.0, 6.0, 10.0],
            edge_fade: 0.1,
        }
    }
}

#[world_component]
impl NeuralFogVolumeComponent {}
