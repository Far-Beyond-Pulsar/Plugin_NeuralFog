//!use neural_fog_volume_row
//!use frame_collision

// ── Neural fog: the density simulation ───────────────────────────────────────
//
// A simulated volume's density is a 3D grid (one band of the ping-pong
// texture per volume, its row index) that evolves every frame:
//
// 1. Semi-Lagrangian advection: each voxel takes the density found upwind of
//    it, along the wind plus a curl-noise turbulence (divergence-free by
//    construction, so the swirls neither pile nor hollow the medium).
// 2. Inflow: where the backtrace leaves the box, patchy fog enters instead,
//    so a volume in a wind keeps refilling as it drifts out.
// 3. Dissipation: the whole band decays exponentially.
// 4. Hard walls: a voxel inside any collider's shape (the frame's collision
//    sources flagged for fluids, placed at their owners) holds no density,
//    so fog is displaced around it and piles against its windward side.
//
// Every loop has a constant bound.

const SIMULATED_SHAPE_KEY: u32 = 0xfffffffeu;
const MAX_SIM_VOLUMES: u32 = 8u;
const MAX_OBSTACLES: u32 = 64u;
// The turbulence's spatial frequency (cycles across the box) and the curl's
// difference step in that space.
const TURB_FREQUENCY: f32 = 2.5;
const CURL_EPSILON: f32 = 0.08;

// Every field is a scalar or a `vec4`, and the struct pads to 64 bytes like
// its Rust mirror (`pass.rs`'s `SimParams`).
struct SimParams {
    // Voxels along one side of a band, and the bands stacked along z.
    side: u32,
    bands: u32,
    // The clamped frame delta in seconds, and the pass's clock for the noise.
    dt: f32,
    time: f32,
    // xyz the wind's world direction (unit), w its speed in metres per second.
    wind: vec4<f32>,
    // The curl-noise turbulence's strength in metres per second.
    turbulence: f32,
    // The density's exponential decay rate per second.
    dissipation: f32,
    // How much fog the inflow brings in (0..1).
    inflow: f32,
    frame: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<uniform> p: SimParams;
@group(0) @binding(1) var<storage, read> volume_rows: array<VolumeRow>;
@group(0) @binding(2) var<storage, read> obstacles: array<PlacedCollider>;
@group(0) @binding(3) var old_density: texture_3d<f32>;
@group(0) @binding(4) var linear_samp: sampler;
@group(0) @binding(5) var new_density: texture_storage_3d<rgba16float, write>;

// ── Noise ─────────────────────────────────────────────────────────────────────

fn hash3(p: vec3<f32>) -> f32 {
    let q = fract(vec3<f32>(dot(p, vec3<f32>(127.1, 311.7, 74.7))));
    return fract(sin(q.x * 78.233 + q.y * 12.9198 + q.z * 269.5) * 43758.5453);
}

// Trilinear value noise in [0, 1].
fn value_noise(x: vec3<f32>) -> f32 {
    let c = vec3<i32>(floor(x));
    let f = fract(x);
    let w = f * f * (3.0 - 2.0 * f);
    let at = vec3<i32>(c.x, c.y, c.z);
    let n000 = hash3(vec3<f32>(at));
    let n100 = hash3(vec3<f32>(at + vec3<i32>(1, 0, 0)));
    let n010 = hash3(vec3<f32>(at + vec3<i32>(0, 1, 0)));
    let n110 = hash3(vec3<f32>(at + vec3<i32>(1, 1, 0)));
    let n001 = hash3(vec3<f32>(at + vec3<i32>(0, 0, 1)));
    let n101 = hash3(vec3<f32>(at + vec3<i32>(1, 0, 1)));
    let n011 = hash3(vec3<f32>(at + vec3<i32>(0, 1, 1)));
    let n111 = hash3(vec3<f32>(at + vec3<i32>(1, 1, 1)));
    let x0 = mix(n000, n100, w.x);
    let x1 = mix(n010, n110, w.x);
    let y0 = mix(x0, x1, w.y);
    let x2 = mix(n001, n101, w.x);
    let x3 = mix(n011, n111, w.x);
    let y1 = mix(x2, x3, w.y);
    return mix(y0, y1, w.z);
}

// A vector noise field with independent components.
fn noise_field(x: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        value_noise(x),
        value_noise(x + vec3<f32>(31.7, 11.3, 57.1)),
        value_noise(x + vec3<f32>(-17.3, 43.9, 8.1)),
    );
}

// The curl of the field (divergence-free): forward differences.
fn curl_noise(x: vec3<f32>) -> vec3<f32> {
    let base = noise_field(x);
    let dx = (noise_field(x + vec3<f32>(CURL_EPSILON, 0.0, 0.0)) - base) / CURL_EPSILON;
    let dy = (noise_field(x + vec3<f32>(0.0, CURL_EPSILON, 0.0)) - base) / CURL_EPSILON;
    let dz = (noise_field(x + vec3<f32>(0.0, 0.0, CURL_EPSILON)) - base) / CURL_EPSILON;
    return vec3<f32>(dz.y - dy.z, dx.z - dz.x, dy.x - dx.y);
}

// The patchy fog the inflow brings in at a voxel the wind left empty.
fn inflow_at(uvw: vec3<f32>, time: f32) -> f32 {
    let n = value_noise(uvw * 3.0 + vec3<f32>(time * 0.15, 0.0, -time * 0.1));
    return smoothstep(0.35, 0.75, n);
}

// ── The step ──────────────────────────────────────────────────────────────────

@compute @workgroup_size(4, 4, 4)
fn cs_simulate(@builtin(global_invocation_id) gid: vec3<u32>) {
    let total = p.bands * p.side;
    if gid.z >= total { return; }
    let band = gid.z / p.side;
    let coord = vec3<u32>(gid.x, gid.y, gid.z % p.side);
    if any(coord >= vec3<u32>(p.side)) || band >= MAX_SIM_VOLUMES { return; }

    let row = volume_rows[band];
    if row.enabled == 0u || row.shape_key != SIMULATED_SHAPE_KEY {
        // Not a simulated volume: keep its band empty.
        textureStore(new_density, vec3<i32>(coord), vec4<f32>(0.0));
        return;
    }

    let uvw = (vec3<f32>(coord) + 0.5) / f32(p.side);

    // The wind plus turbulence in the world, then as a uvw offset per second.
    let vel = p.wind.xyz * p.wind.w
        + curl_noise(uvw * TURB_FREQUENCY + vec3<f32>(0.0, p.time * 0.05, 0.0)) * p.turbulence;
    let step_uvw = 0.5 * vec3<f32>(
        dot(row.inv0.xyz, vel),
        dot(row.inv1.xyz, vel),
        dot(row.inv2.xyz, vel),
    ) * p.dt;

    var src = uvw - step_uvw;
    var rho: f32;
    if all(src >= vec3<f32>(0.0)) && all(src <= vec3<f32>(1.0)) {
        let half = 0.5 / f32(p.side);
        let z = (f32(band) + clamp(src.z, half, 1.0 - half)) / f32(p.bands);
        rho = textureSampleLevel(old_density, linear_samp, vec3<f32>(src.xy, z), 0.0).r;
    } else {
        rho = inflow_at(uvw, p.time) * p.inflow;
    }
    rho *= exp(-p.dissipation * p.dt);

    // Hard walls: the voxel's frame position, then every collider's shape.
    let q = uvw * 2.0 - 1.0;
    let r0 = row.inv0.xyz * row.extent.x;
    let r1 = row.inv1.xyz * row.extent.y;
    let r2 = row.inv2.xyz * row.extent.z;
    let local_centre = -vec3<f32>(row.inv0.w * row.extent.x, row.inv1.w * row.extent.y, row.inv2.w * row.extent.z);
    let centre = r0 * local_centre.x + r1 * local_centre.y + r2 * local_centre.z;
    let pos = centre + q.x * r0 + q.y * r1 + q.z * r2;
    for (var o = 0u; o < MAX_OBSTACLES; o++) {
        if o >= arrayLength(&obstacles) { break; }
        let ob = obstacles[o];
        // An unplaced row is all zero (no shape), never inside.
        if placed_collider_sdf(ob, pos) < 0.0 {
            rho = 0.0;
            break;
        }
    }

    textureStore(new_density, vec3<i32>(coord), vec4<f32>(rho, 0.0, 0.0, 1.0));
}