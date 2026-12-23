//! Neural Fog (`pulsar.neural_fog`): the component crate.
//!
//! - [`NeuralFogVolumeComponent`]: a box of fog around its owner, shaped by a
//!   trained preset family or a `.vol` file.
//! - Its source row ([`NeuralFogSourceRow`]), which SceneDB derives from the
//!   authored value and the plugin's row join places at the owner.
//! - The plugin's Helio feature ([`render_features`]) and scene rows
//!   ([`register_columns`], [`derivation`]).
//!
//! This crate registers nothing itself: the plugin's root crate
//! (`neural_fog_plugin`) does.

#[cfg(feature = "gpu")]
mod rows;
#[cfg(feature = "gpu")]
pub use rows::*;

pub mod component;

pub use component::*;

