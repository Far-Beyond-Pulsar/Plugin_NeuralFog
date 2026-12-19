# Plugin_NeuralFog

`pulsar.neural_fog`: bounded fog volumes whose multiple scattering comes from
a small frozen network. Pulsar-Native vendors this repository at
`plugins/vendor/neural_fog`; it builds only inside a Pulsar-Native checkout.

Before any change here, load the **`helio-architecture`** skill
(`crates/renderer/helio/.agents/skills/helio-architecture/SKILL.md` in a
Pulsar-Native checkout) and end with its report section.

```
cargo test -p helio-pass-neural-fog -p neural_fog_component -p neural_fog_plugin
```
