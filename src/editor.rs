//! What the neural fog plugin registers for the editor.

use neural_fog_editor::{labels, level_editor};
use ui_level_editor::extend::{CreateEntry, EnvironmentListing};

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.add(CreateEntry {
        origin: p.origin(),
        id: "environment_neural_fog_volume",
        menu_label: None,
        environment_label: Some(labels::neural_fog_volume),
        quick_add: None,
        offered: None,
        order: 450,
        create: level_editor::add_neural_fog_volume,
    });

    p.add(EnvironmentListing {
        origin: p.origin(),
        class_name: "NeuralFogVolumeComponent",
        label: labels::neural_fog_volume,
        order: 50,
        create_entry: Some("environment_neural_fog_volume"),
    });
}
