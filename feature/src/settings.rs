//! Neural fog's host settings (`helio_settings`): how it is computed. What the
//! fog is made of is its components'.

use helio_settings::{choice, number, pick, toggle, Group, Resolved};

pub static NEURAL_FOG: Group = Group {
    key: "neural_fog",
    title: "Neural Fog",
    description: "Fog volumes with multiple scattering from a small network",
    settings: &[
        toggle(
            "enabled",
            "Neural Fog",
            "Neural Fog",
            true,
            "Compute neural fog volumes. Off, the frame has no neural fog pass",
        ),
        pick(
            "resolution",
            "Neural Fog Resolution",
            "Quality",
            &[
                choice("quarter", "Quarter (each side /4)"),
                choice("half", "Half (each side /2)"),
                choice("full", "Full"),
            ],
            "half",
            "The march's resolution against the frame's",
        ),
        pick(
            "steps",
            "Neural Fog Steps",
            "Quality",
            &[
                choice("32", "32 (Low)"),
                choice("64", "64 (Medium)"),
                choice("96", "96 (High)"),
                choice("128", "128 (as trained)"),
            ],
            "64",
            "Samples along each ray through a volume",
        ),
        pick(
            "network_rate",
            "Neural Fog Network Rate",
            "Quality",
            &[
                choice("1", "Every step"),
                choice("2", "Every 2nd step"),
                choice("4", "Every 4th step"),
            ],
            "2",
            "How often the multiple-scattering network runs along a ray",
        ),
        toggle(
            "local_lights",
            "Neural Fog Local Lights",
            "Lights",
            true,
            "Point and spot lights light the fog (single scattering only)",
        ),
        number(
            "temporal_blend",
            "Neural Fog Responsiveness",
            "Temporal",
            (0.03, 0.5, 0.01),
            0.1,
            "How much of each frame the fog takes: lower is smoother and slower to follow changes",
        ),
        pick(
            "simulation_resolution",
            "Neural Fog Simulation Resolution",
            "Simulation",
            &[
                choice("32", "32 (Low)"),
                choice("64", "64 (Medium)"),
                choice("128", "128 (High)"),
            ],
            "64",
            "Voxels along one side of a simulated volume's density grid; higher resolves finer swirls and thinner walls at more memory and compute",
        ),
        number(
            "simulation_wind_speed",
            "Neural Fog Simulation Wind Speed",
            "Simulation",
            (0.0, 10.0, 0.1),
            1.0,
            "The wind's speed in metres per second that carries simulated fog along its direction",
        ),
        number(
            "simulation_wind_yaw",
            "Neural Fog Simulation Wind Direction",
            "Simulation",
            (0.0, 360.0, 5.0),
            0.0,
            "The wind's direction in degrees around the world's up axis (0: along +X)",
        ),
        number(
            "simulation_turbulence",
            "Neural Fog Simulation Turbulence",
            "Simulation",
            (0.0, 4.0, 0.1),
            0.8,
            "The curl-noise turbulence's strength in metres per second: the swirls that keep the fog alive",
        ),
        number(
            "simulation_dissipation",
            "Neural Fog Simulation Dissipation",
            "Simulation",
            (0.0, 1.0, 0.01),
            0.05,
            "How fast simulated fog fades per second once it is in place",
        ),
    ],
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NeuralFogSettings {
    pub enabled: bool,
    /// The march's grid is the frame's size over this.
    pub divisor: u32,
    pub steps: u32,
    /// Steps between network evaluations.
    pub ms_interval: u32,
    pub local_lights: bool,
    pub temporal_blend: f32,
    /// Voxels along one side of a simulated volume's density grid.
    pub sim_side: u32,
    /// The wind's speed in metres per second.
    pub wind_speed: f32,
    /// The wind's yaw in degrees around the world's up axis.
    pub wind_yaw_deg: f32,
    /// The curl-noise turbulence's strength in metres per second.
    pub turbulence: f32,
    /// The density's exponential decay rate per second.
    pub dissipation: f32,
}

impl Default for NeuralFogSettings {
    fn default() -> Self {
        Self::from_settings(&NEURAL_FOG.defaults())
    }
}

impl NeuralFogSettings {
    pub fn from_settings(settings: &Resolved) -> Self {
        debug_assert!(std::ptr::eq(settings.group(), &NEURAL_FOG));
        Self {
            enabled: settings.bool("enabled"),
            divisor: match settings.text("resolution") {
                "full" => 1,
                "quarter" => 4,
                _ => 2,
            },
            steps: settings.text("steps").parse().unwrap_or(64),
            ms_interval: settings.text("network_rate").parse().unwrap_or(2),
            local_lights: settings.bool("local_lights"),
            temporal_blend: settings.number("temporal_blend") as f32,
            sim_side: settings.text("simulation_resolution").parse().unwrap_or(64),
            wind_speed: settings.number("simulation_wind_speed") as f32,
            wind_yaw_deg: settings.number("simulation_wind_yaw") as f32,
            turbulence: settings.number("simulation_turbulence") as f32,
            dissipation: settings.number("simulation_dissipation") as f32,
        }
    }
}
