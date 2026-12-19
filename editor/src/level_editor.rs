//! Neural fog in the level editor's environment mixer.

use neural_fog_component::NeuralFogVolumeComponent;
use ui_level_editor::LevelEditorState;
use ui_level_editor::commands::{CommandResult, TypedComponent};
use ui_level_editor::extend::add_object;
use ui_level_editor::scene_edit::{ObjectType, Transform};

/// A default neural fog volume, as one undoable command.
pub fn add_neural_fog_volume(state: &mut LevelEditorState) -> CommandResult {
    add_object(
        state,
        "Neural Fog Volume",
        ObjectType::Empty,
        Transform::default(),
        vec![TypedComponent::new(NeuralFogVolumeComponent::default())],
    )
}
