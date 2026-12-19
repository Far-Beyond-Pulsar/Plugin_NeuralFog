//! What the neural fog plugin registers for a game (and the editor).

use engine_backend::scene::SceneRowsRegistration;
use engine_backend::scene::{ClassSpec, ComponentsBuilder};
use engine_backend::subsystems::render::RenderFeatureRegistration;
use neural_fog_component::NeuralFogVolumeComponent;

/// The pass's settings from the project's `neural_fog` settings.
fn configure_renderer(config: helio::RendererConfig) -> helio::RendererConfig {
    use engine_backend::subsystems::render::helio_renderer::project_settings;
    config.with_feature(helio_pass_neural_fog::NeuralFogSettings::from_settings(
        &project_settings::resolved(&helio_pass_neural_fog::NEURAL_FOG),
    ))
}

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
    p.components()
        .class::<NeuralFogVolumeComponent>(ClassSpec::default());

    // The volumes' source rows and the join that places each at its owner.
    p.add(SceneRowsRegistration {
        origin: p.origin(),
        name: "neural_fog.rows",
        register_columns: neural_fog_component::register_columns,
        derivation: Some(neural_fog_component::derivation),
    });

    p.add(RenderFeatureRegistration {
        origin: p.origin(),
        features: neural_fog_component::render_features,
        configure: configure_renderer,
    });

    p.add(
        pulsar_settings::project::rendering::SettingsGroupRegistration {
            origin: p.origin(),
            group: &helio_pass_neural_fog::NEURAL_FOG,
        },
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn registers_its_feature() {
        let features =
            engine_backend::subsystems::render::helio_renderer::render_features::plugin_features();
        assert!(
            features.ids().contains(&"helio.neural_fog"),
            "features: {:?}",
            features.ids()
        );
    }

    #[test]
    fn every_registration_resolves_to_the_plugin() {
        let ours: Vec<_> = pulsar_plugins::contributions()
            .into_iter()
            .filter(|summary| summary.origin == pulsar_plugins::origin!())
            .collect();
        assert!(
            ours.iter()
                .any(|summary| summary.category == "component.class")
        );
        for summary in &ours {
            assert_eq!(
                pulsar_plugins::plugin_of(summary.origin).map(|plugin| plugin.id.as_str()),
                Some("pulsar.neural_fog"),
                "{summary:?}"
            );
        }
    }
}
