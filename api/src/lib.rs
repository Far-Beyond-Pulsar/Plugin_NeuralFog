//! The neural fog feature's public contract.
//!
//! Colliders displace simulated fog through hitboxes: whatever owns them
//! (physics) derives one source row per collider under
//! [`NEURAL_FOG_OBSTACLE_SOURCES_BUFFER`], laid out as
//! [`NEURAL_FOG_OBSTACLE_SOURCE_ROW_BYTES`] describes; neural fog's row join
//! places each at its owner's transform into the rows the simulation reads.
//! The producer depends on this crate only: it names no pass and no backend.

/// The buffer colliders' obstacle source rows live in.
pub const NEURAL_FOG_OBSTACLE_SOURCES_BUFFER: &str = "neural_fog_obstacle_sources";
/// An obstacle source row's byte size (12 `f32` words).
pub const NEURAL_FOG_OBSTACLE_SOURCE_ROW_BYTES: u64 = 12 * 4;
/// A source row's interaction word: zero for a collider that does not
/// displace fog, which the join skips.
pub const NEURAL_FOG_OBSTACLE_GATE_WORD: u32 = 2;

/// The obstacle shape kinds a source row's shape word may hold. Mesh and
/// convex-hull colliders derive no row (they have no compact SDF); their
/// owners' fog is displaced by nothing until a kind grows one.
pub mod shape {
    pub const BOX: u32 = 0;
    pub const SPHERE: u32 = 1;
    pub const CAPSULE: u32 = 2;
    pub const CYLINDER: u32 = 3;
    pub const CONE: u32 = 4;
}

// The obstacle source row's word layout (`f32`s, except the two integer
// words):
//
// - `[0]` the push's edge softness in metres, how far past the shape's
//   bounds its influence fades out;
// - `[1]` the push's strength;
// - `[2]` the interaction flag ([`NEURAL_FOG_OBSTACLE_GATE_WORD`], `u32`);
// - `[3]` the [`shape`] kind (`u32`);
// - `[4..7]` the shape's centre offset from the owner's origin, in the
//   owner's space (`w` unused);
// - `[8..10]` the dimensions: a box's half extents, otherwise radius and
//   full length along the axis;
// - `[11]` the axis a capsule, cylinder or cone runs along, in the owner's
//   space (0 X, 1 Y, 2 Z).