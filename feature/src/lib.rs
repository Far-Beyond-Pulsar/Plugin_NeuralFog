//! Neural fog: bounded volumes of fog whose multiple scattering is predicted
//! by a small frozen network (`neural-volumetric-renderer`).
//!
//! - [`NeuralFogVolumeRow`]: the row the march reads (this crate owns its
//!   layout; the component crate asserts its source row matches).
//! - [`NeuralFogPass`]: resolve, march (reduced resolution), temporal,
//!   composite (`color * transmittance + scatter`).
//! - [`shapes`]: the density shapes (procedural presets and `.vol` files),
//!   made on a worker and kept in one 3D atlas of the shapes in use.
//! - [`weights`]: the network, with the CPU evaluation the shader mirrors.

pub mod feature;
mod pass;
pub mod presets;
mod rng;
pub mod scene_rows;
pub mod settings;
pub mod shapes;
pub mod volume;
pub mod weights;

pub use feature::NeuralFogFeature;
pub use pass::{NeuralFogPass, DEBUG_VIEWS, DEBUG_VIEW_FIRST};
pub use settings::{NeuralFogSettings, NEURAL_FOG};

/// Graph key of the scene colour with neural fog composited.
pub const NEURAL_FOGGED_HDR: &str = "neural_fogged_hdr";
/// The volume rows' buffer ([`NeuralFogVolumeRow`], [`MAX_VOLUMES`]).
pub const NEURAL_FOG_VOLUMES: &str = "neural_fog_volumes";

// The shader's bounds (`shaders/neural_fog_march.wgsl` declares the same; a
// test reads them from the source).
pub const MAX_VOLUMES: u32 = 64;
pub const MAX_PIXEL_VOLUMES: u32 = 4;
pub const MAX_VOLUME_LIGHTS: u32 = 4;
/// Distinct density shapes resident at once.
pub const MAX_SHAPES: u32 = 8;
pub const MAX_STEPS: u32 = 128;
pub const MAX_LIGHT_SCAN: u32 = 256;
/// Voxels along one side of a density shape, the resolution the network was
/// trained at (its probe mips cover the same physical scales).
pub const SHAPE_SIDE: u32 = 128;

/// One neural fog volume (28 words): the frame-to-box transform (the frame's
/// space into `[-1, 1]^3`), then its medium.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct NeuralFogVolumeRow {
    /// Three rows of a 3x4 affine matrix, translation in `w`.
    pub inv: [[f32; 4]; 3],
    pub enabled: u32,
    /// The density shape ([`shapes::ShapeSource::key`]).
    pub shape_key: u32,
    /// Extinction per metre where the shape is densest.
    pub density: f32,
    pub anisotropy: f32,
    /// rgb albedo, w the multiple scattering's strength (1: as trained).
    pub albedo: [f32; 4],
    /// rgb emission per metre, w the edge fade (fraction of the half extent).
    pub emission: [f32; 4],
    /// Half extents in metres, w the light intensity multiplier.
    pub extent: [f32; 4],
}

impl Default for NeuralFogVolumeRow {
    fn default() -> Self {
        Self {
            inv: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
            enabled: 1,
            shape_key: 0,
            density: 0.6,
            anisotropy: 0.4,
            albedo: [0.9, 0.9, 0.9, 1.0],
            emission: [0.0; 4],
            extent: [1.0, 1.0, 1.0, 1.0],
        }
    }
}

// SAFETY: `#[repr(C)]` bytemuck `Pod` row with no padding.
unsafe impl pulsar_scenedb::Pod for NeuralFogVolumeRow {}

/// The buffer the march reads [`NeuralFogVolumeRow`]s from.
pub const NEURAL_FOG_VOLUME_ROWS: helio_core::BufferContract<NeuralFogVolumeRow> =
    helio_core::BufferContract::new(NEURAL_FOG_VOLUMES);

#[cfg(test)]
pub(crate) const MARCH_SHADER: &str = include_str!("../shaders/neural_fog_march.wgsl");
#[cfg(test)]
pub(crate) const MLP_SHADER: &str = include_str!("../shaders/neural_fog_mlp.wgsl");

/// The network's shader, included by the march.
pub const MLP_SNIPPET: helio_core::shader::ShaderSnippet =
    helio_core::wgsl_snippet!("//!use neural_fog_mlp", "../shaders/neural_fog_mlp.wgsl");

#[cfg(test)]
mod tests;
