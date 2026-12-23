//! What the neural fog plugin registers for a game that draws (and the editor). A
//! dedicated server is built without it.

use engine_backend::scene::SceneRowsRegistration;
use engine_backend::subsystems::render::RenderFeatureRegistration;

/// The pass's settings from the project's `neural_fog` settings.
fn configure_renderer(config: helio::RendererConfig) -> helio::RendererConfig {
    use engine_backend::subsystems::render::helio_renderer::project_settings;
    config.with_feature(helio_pass_neural_fog::NeuralFogSettings::from_settings(
        &project_settings::resolved(&helio_pass_neural_fog::NEURAL_FOG),
    ))
}

pub(crate) fn build(p: &mut pulsar_plugins::PluginBuilder) {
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
