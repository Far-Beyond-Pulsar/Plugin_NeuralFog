//! What the level editor calls this plugin's entries, in the current language (`locales/`).

pub fn neural_fog_volume() -> String {
    rust_i18n::t!("NeuralFog.Label.NeuralFogVolume").into_owned()
}
