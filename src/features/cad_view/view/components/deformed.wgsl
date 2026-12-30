@group(0) @binding(3) var<storage, read> deformed_shells: array<vec4f>;

fn cubic_bezier(p0: vec3f, p1: vec3f, p2: vec3f, p3: vec3f, t: f32) -> vec3f {
    let s = 1.0 - t;
    return s * s * s * p0 + 3.0 * s * t * (s * p1 + t * p2) + t * t * t * p3;
}

fn bezier_strip(
    index: u32,
    p0: vec3f,
    p1: vec3f,
    p2: vec3f,
    p3: vec3f,
    half_width: f32,
    tint: vec3f,
) -> FrameVertex {
    // Each pair of strip vertices straddles the projected cubic.
    let t = f32(index / 2u) / CURVE_INTERVALS;
    let s = 1.0 - t;
    let point = cubic_bezier(p0, p1, p2, p3, t);
    let tangent = s * s * (p1 - p0) + 2.0 * s * t * (p2 - p1) + t * t * (p3 - p2);
    let direction = tangent.x * view.xy.xy + tangent.y * view.xy.zw + tangent.z * view.z_phase.xy;
    let span = length(direction);
    var normal = vec2f(0);
    if span > 0.0 {
        normal = vec2f(-direction.y, direction.x) / span;
    }
    let across = select(-1.0, 1.0, index % 2u == 1u) * raster_extent(half_width);
    let pixel = project(point) + normal * across;
    return FrameVertex(vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1), tint, across);
}

@vertex
fn deformed_frame_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) p0: vec3f,
    @location(1) p1: vec3f,
    @location(2) p2: vec3f,
    @location(3) p3: vec3f,
) -> FrameVertex {
    return bezier_strip(index, p0, p1, p2, p3, FRAME_HALF_WIDTH, DEFORMED_FRAME[view.palette]);
}

@vertex
fn deformed_shell_edge_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) p0: vec3f,
    @location(1) p1: vec3f,
    @location(2) p2: vec3f,
    @location(3) p3: vec3f,
) -> FrameVertex {
    return bezier_strip(index, p0, p1, p2, p3, SHELL_EDGE_HALF_WIDTH, DEFORMED_FRAME[view.palette]);
}

@fragment
fn deformed_shell_edge_fragment(edge: FrameVertex) -> @location(0) vec4f {
    return vec4f(edge.tint, coverage(SHELL_EDGE_HALF_WIDTH - abs(edge.across)));
}

@vertex
fn deformed_shell_fill_vertex(
    @builtin(vertex_index) index: u32,
    @builtin(instance_index) instance: u32,
) -> @builtin(position) vec4f {
    let cell = index / 6u;
    let cx = cell % SHELL_PATCH_DIVS;
    let cy = cell / SHELL_PATCH_DIVS;
    let offsets = array(
        vec2u(0u, 0u), vec2u(1u, 0u), vec2u(0u, 1u),
        vec2u(0u, 1u), vec2u(1u, 0u), vec2u(1u, 1u),
    );
    let corner = offsets[index % 6u];
    let u = f32(cx + corner.x) / f32(SHELL_PATCH_DIVS);
    let v = f32(cy + corner.y) / f32(SHELL_PATCH_DIVS);

    let base = instance * 12u;
    let p0 = deformed_shells[base + 0u].xyz;
    let p1 = deformed_shells[base + 1u].xyz;
    let p2 = deformed_shells[base + 2u].xyz;
    let p3 = deformed_shells[base + 3u].xyz;
    let b1 = deformed_shells[base + 4u].xyz;
    let b2 = deformed_shells[base + 5u].xyz;
    let r1 = deformed_shells[base + 6u].xyz;
    let r2 = deformed_shells[base + 7u].xyz;
    let t1 = deformed_shells[base + 8u].xyz;
    let t2 = deformed_shells[base + 9u].xyz;
    let l1 = deformed_shells[base + 10u].xyz;
    let l2 = deformed_shells[base + 11u].xyz;

    let bottom = cubic_bezier(p0, b1, b2, p1, u);
    let top = cubic_bezier(p3, t1, t2, p2, u);
    let left = cubic_bezier(p0, l1, l2, p3, v);
    let right = cubic_bezier(p1, r1, r2, p2, v);
    let bilinear = mix(mix(p0, p1, u), mix(p3, p2, u), v);
    let point = (1.0 - v) * bottom + v * top + (1.0 - u) * left + u * right - bilinear;

    return vec4f(project(point) * vec2f(2, -2) / view.viewport.xy, 0, 1);
}

@fragment
fn deformed_shell_fill_fragment() -> @location(0) vec4f {
    return DEFORMED_SHELL_FILL[view.palette];
}
