// The scene's shaders: flat-shaded meshes lit as three.js's standard material (roughness 0.8, no
// metal) lights them under a hemisphere light and a sun, its diffuse part and the sun's GGX
// highlight, lines for the grid and the outline, both under the ground's fog; and the blit that
// shows the finished picture in egui's pass.

struct Frame {
    view_proj: mat4x4<f32>,
    view: mat4x4<f32>,
    // the sun's direction toward it, and its strength in w
    sun: vec4<f32>,
    // the hemisphere's sky and ground colors (linear), its strength in the sky's w
    sky: vec4<f32>,
    ground: vec4<f32>,
    // the fog's color (linear), and where it starts and ends (view distance)
    fog_color: vec4<f32>,
    fog: vec4<f32>,
    // where the camera stands, in the world
    eye: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;

struct MeshIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) m0: vec4<f32>,
    @location(3) m1: vec4<f32>,
    @location(4) m2: vec4<f32>,
    @location(5) m3: vec4<f32>,
    @location(6) n0: vec4<f32>,
    @location(7) n1: vec4<f32>,
    @location(8) n2: vec4<f32>,
    @location(9) color: vec4<f32>,
};

struct MeshOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) depth: f32,
    @location(3) world: vec3<f32>,
};

@vertex
fn mesh_vs(in: MeshIn) -> MeshOut {
    let model = mat4x4<f32>(in.m0, in.m1, in.m2, in.m3);
    let normals = mat3x3<f32>(in.n0.xyz, in.n1.xyz, in.n2.xyz);
    let world = model * vec4<f32>(in.position, 1.0);
    var out: MeshOut;
    out.clip = frame.view_proj * world;
    out.normal = normalize(normals * in.normal);
    out.color = in.color;
    out.depth = -(frame.view * world).z;
    out.world = world.xyz;
    return out;
}

const RECIPROCAL_PI: f32 = 0.3183098861837907;

fn fogged(color: vec3<f32>, depth: f32) -> vec3<f32> {
    let k = smoothstep(frame.fog.x, frame.fog.y, depth);
    return mix(color, frame.fog_color.rgb, k);
}

// The standard material's roughness, and the reflectance of a surface that is no metal.
const ROUGHNESS: f32 = 0.8;
const F0: f32 = 0.04;

// three.js's BRDF_GGX: Schlick's Fresnel, the height-correlated Smith visibility and the GGX
// distribution, for a light from `l` seen from `v` on a surface facing `n`.
fn ggx(l: vec3<f32>, v: vec3<f32>, n: vec3<f32>) -> f32 {
    let alpha = ROUGHNESS * ROUGHNESS;
    let a2 = alpha * alpha;
    let h = normalize(l + v);
    let nl = clamp(dot(n, l), 0.0, 1.0);
    let nv = clamp(dot(n, v), 0.0, 1.0);
    let nh = clamp(dot(n, h), 0.0, 1.0);
    let vh = clamp(dot(v, h), 0.0, 1.0);
    let fresnel = F0 + (1.0 - F0) * pow(1.0 - vh, 5.0);
    let gv = nl * sqrt(a2 + (1.0 - a2) * nv * nv);
    let gl = nv * sqrt(a2 + (1.0 - a2) * nl * nl);
    let visibility = 0.5 / max(gv + gl, 1e-6);
    let denominator = nh * nh * (a2 - 1.0) + 1.0;
    let distribution = RECIPROCAL_PI * a2 / (denominator * denominator);
    return fresnel * visibility * distribution;
}

@fragment
fn mesh_fs(in: MeshOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let v = normalize(frame.eye.xyz - in.world);
    let hemi = mix(frame.ground.rgb, frame.sky.rgb, 0.5 * n.y + 0.5) * frame.sky.w;
    let direct = max(dot(n, frame.sun.xyz), 0.0) * frame.sun.w;
    let diffuse = in.color.rgb * RECIPROCAL_PI * (hemi + vec3<f32>(direct));
    let specular = direct * ggx(frame.sun.xyz, v, n);
    return vec4<f32>(fogged(diffuse + vec3<f32>(specular), in.depth), 1.0);
}

struct LineIn {
    @location(0) position: vec3<f32>,
    @location(1) color: vec4<f32>,
};

struct LineOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) depth: f32,
};

@vertex
fn line_vs(in: LineIn) -> LineOut {
    let world = vec4<f32>(in.position, 1.0);
    var out: LineOut;
    out.clip = frame.view_proj * world;
    out.color = in.color;
    out.depth = -(frame.view * world).z;
    return out;
}

@fragment
fn line_fs(in: LineOut) -> @location(0) vec4<f32> {
    // straight alpha, blended over what is drawn
    return vec4<f32>(fogged(in.color.rgb, in.depth), in.color.a);
}

// The blit: one triangle over the callback's viewport, sampling the resolved picture.

struct BlitOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn blit_vs(@builtin(vertex_index) index: u32) -> BlitOut {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: BlitOut;
    out.clip = vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    out.uv = uv;
    return out;
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var picture_sampler: sampler;

fn gamma_from_linear(linear: vec3<f32>) -> vec3<f32> {
    let cutoff = linear < vec3<f32>(0.0031308);
    let lower = linear * vec3<f32>(12.92);
    let higher = vec3<f32>(1.055) * pow(linear, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(higher, lower, cutoff);
}

// egui draws into a target that is not sRGB-encoded, with its colors in gamma space; the picture is
// sampled as linear and written out in gamma, as egui's own colors are.
@fragment
fn blit_fs_gamma(in: BlitOut) -> @location(0) vec4<f32> {
    let color = textureSample(picture, picture_sampler, in.uv);
    return vec4<f32>(gamma_from_linear(clamp(color.rgb, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}

// A target that encodes sRGB itself takes linear colors.
@fragment
fn blit_fs_linear(in: BlitOut) -> @location(0) vec4<f32> {
    let color = textureSample(picture, picture_sampler, in.uv);
    return vec4<f32>(color.rgb, 1.0);
}
