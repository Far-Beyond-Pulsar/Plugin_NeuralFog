//! Neural fog's scene rows: the component's source rows placed into the rows
//! the march reads (a row join), the volume's transform coming from its owner.
//! The obstacle table places the frame's collision sources flagged for fluids
//! (`helio_frame_api::collision`; physics derives them from its colliders) at
//! their owners into the rows the simulation reads; with no producer the
//! source buffer is absent and the table places nothing.

use helio_frame_api::collision;
use helio_scene_join::{
    placement::GATE_HIDDEN, BufferKey, Placement, RowJoin, RowJoinKeys, RowTable,
};

const VOLUME_PLACEMENT: Placement = Placement::new(
    "neural_fog_volumes",
    include_str!("../shaders/rows_neural_fog_volume.wgsl"),
)
.from_owner();

/// A source row: local size vec4, then the `NeuralFogVolumeRow` (28 words) with
/// its matrix and half extents left to the join.
pub const VOLUME_SOURCE_ROW_BYTES: u64 = 32 * 4;
/// The source word of `enabled` (after the size vec4 and the matrix).
const VOLUME_ENABLED_WORD: u32 = 4 + 12;

/// Where neural fog's own source rows live.
#[derive(Clone, Copy, Debug)]
pub struct NeuralFogRowSources {
    /// The volumes' source rows (`neural_fog_sources`).
    pub volumes: BufferKey,
}

/// Neural fog's row join over the source rows at `sources`.
pub fn scene_rows(device: &wgpu::Device, keys: RowJoinKeys, sources: NeuralFogRowSources) -> RowJoin {
    RowJoin::new(
        device,
        "NeuralFogRows",
        keys,
        vec![
            RowTable::new(
                "Neural Fog Rows Volumes",
                BufferKey::of(crate::NEURAL_FOG_VOLUMES),
                sources.volumes,
                VOLUME_SOURCE_ROW_BYTES,
                28,
                GATE_HIDDEN,
            )
            .placed_by(VOLUME_PLACEMENT)
            .gated_on(VOLUME_ENABLED_WORD)
            .packed(crate::MAX_VOLUMES),
            collision::table(
                "Neural Fog Rows Obstacles",
                crate::NEURAL_FOG_OBSTACLE_ROWS.key(),
                collision::effects::FLUIDS,
                crate::MAX_OBSTACLES,
            ),
        ],
    )
}
