struct ShellContourParams {
    bounds: vec4f, // xyz: bounding sphere center, w: 1 / (2.02 * radius)
}

@group(0) @binding(4) var<storage, read> shell_contours: array<vec4f>;
@group(0) @binding(5) var<uniform> contour_params: ShellContourParams;
@group(0) @binding(6) var shell_contour_tex: texture_2d<f32>;
@group(0) @binding(7) var shell_contour_sampler: sampler;

struct ShellContourVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) vals: vec4f,
}

@vertex
fn shell_contour_vertex(
    @builtin(vertex_index) index: u32,
    @builtin(instance_index) instance: u32,
) -> ShellContourVertex {
    let cell = index / 6u;
    let cx = cell % SHELL_CONTOUR_DIVS;
    let cy = cell / SHELL_CONTOUR_DIVS;
    let offsets = array(
        vec2u(0u, 0u), vec2u(1u, 0u), vec2u(0u, 1u),
        vec2u(0u, 1u), vec2u(1u, 0u), vec2u(1u, 1u),
    );
    let corner = offsets[index % 6u];
    let u = f32(cx + corner.x) / f32(SHELL_CONTOUR_DIVS);
    let v = f32(cy + corner.y) / f32(SHELL_CONTOUR_DIVS);

    let base = instance * 4u;
    let c0 = shell_contours[base + 0u];
    let c1 = shell_contours[base + 1u];
    let c2 = shell_contours[base + 2u];
    let c3 = shell_contours[base + 3u];

    let point = mix(mix(c0.xyz, c1.xyz, u), mix(c3.xyz, c2.xyz, u), v);
    let right = vec3f(view.xy.x, view.xy.z, view.z_phase.x);
    let down = vec3f(view.xy.y, view.xy.w, view.z_phase.y);
    let forward = cross(down, right);
    let z = clamp(0.5 + dot(point - contour_params.bounds.xyz, -forward) * contour_params.bounds.w, 0.001, 0.999);
    let xy = project(point) * vec2f(2.0, -2.0) / view.viewport.xy;
    let vals = vec4f(c0.w, c1.w, c2.w, c3.w);
    // With C = D the physical weights of B and C are u*(1-v) and v.
    // Interpolate these weights directly across the rasterized triangle.
    let uv = select(vec2f(u, v), vec2f(u * (1.0 - v), v), c3.w < 0.0);
    return ShellContourVertex(vec4f(xy, z, 1.0), uv, vals);
}

fn sample_colormap(t: f32) -> vec3f {
    let s = clamp(t, 0.0, 1.0) * 4.0;
    let i = min(u32(floor(s)), 3u);
    let f = s - f32(i);
    return mix(SHELL_CONTOUR_SPECTRUM[i], SHELL_CONTOUR_SPECTRUM[i + 1u], f);
}

@fragment
fn shell_contour_fragment(input: ShellContourVertex) -> @location(0) vec4f {
    let u = input.uv.x;
    let v = input.uv.y;
    let a = input.vals;
    let linear = dot(a.xyz, vec3f(1.0 - u - v, u, v));
    let bilinear = mix(mix(a.x, a.y, u), mix(a.w, a.z, u), v);
    let t = clamp(select(bilinear, linear, a.w < 0.0), 0.0, 1.0);
    let scaled = t * SHELL_CONTOUR_BANDS;
    let band = floor(scaled);
    let frac = scaled - band;
    let w = max(fwidth(scaled), 1e-4) * 1.25;
    let banded_t = clamp((band + smoothstep(1.0 - w, 1.0, frac)) / SHELL_CONTOUR_BANDS, 0.0, 1.0);
    let rgb = sample_colormap(banded_t);
    return vec4f(rgb, SHELL_CONTOUR_OPACITY);
}

struct ShellContourBlitVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn shell_contour_blit_vertex(@builtin(vertex_index) index: u32) -> ShellContourBlitVertex {
    let corners = array(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    let pos = corners[index];
    let uv = vec2f(pos.x * 0.5 + 0.5, 0.5 - pos.y * 0.5);
    return ShellContourBlitVertex(vec4f(pos, 0.0, 1.0), uv);
}

@fragment
fn shell_contour_blit_fragment(input: ShellContourBlitVertex) -> @location(0) vec4f {
    return textureSample(shell_contour_tex, shell_contour_sampler, input.uv);
}
