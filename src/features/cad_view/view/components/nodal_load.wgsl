// Each component occupies a tight screen-space quad, independent of zoom.
struct LoadVertex {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) @interpolate(flat) extent: f32,
    @location(2) @interpolate(flat) depth: f32,
    @location(3) @interpolate(flat) moment: f32,
}

fn load_direction(axis: vec3f) -> vec3f {
    let right = vec3f(view.xy.x, view.xy.z, view.z_phase.x);
    let down = vec3f(view.xy.y, view.xy.w, view.z_phase.y);
    let projected = vec2f(dot(axis, right), dot(axis, down));
    let span = length(projected);
    if span < LOAD_AXIS_THRESHOLD {
        // Screen Y points down, so down cross right points toward the viewer.
        let depth = dot(axis, cross(down, right));
        // Keep the dot and cross off the in-plane axes and on opposite sides.
        return vec3f(normalize(vec2f(1, -1)) * sign(depth), depth);
    }
    return vec3f(projected / span, 0);
}

fn load_quad(index: u32, tip: vec2f, direction: vec3f, extent: f32, moment: f32) -> LoadVertex {
    let corners = array(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1),
                        vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
    let corner = corners[index];
    let midpoint = extent * 0.5;
    var local = vec2f(midpoint + corner.x * raster_extent(midpoint),
                      corner.y * raster_extent(TIP_LENGTH * TIP_SLOPE));
    if direction.z != 0.0 {
        local = corner * raster_extent(LOAD_END_RADIUS + SHAFT_HALF_WIDTH);
    }
    let normal = vec2f(-direction.y, direction.x);
    let pixel = tip - direction.xy * local.x + normal * local.y;
    return LoadVertex(vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1),
                      local, extent, direction.z, moment);
}

fn load_head(p: vec2f) -> f32 {
    return min(p.x * TIP_SLOPE - abs(p.y), TIP_LENGTH - p.x);
}

fn load_alpha(glyph: LoadVertex) -> f32 {
    let p = glyph.local;
    if glyph.depth != 0.0 {
        let radial = length(p);
        let ring = abs(radial - LOAD_END_RADIUS);
        let mark = select(abs(abs(p.x) - abs(p.y)), radial, glyph.depth > 0.0);
        return coverage(SHAFT_HALF_WIDTH - min(ring, max(mark, radial - LOAD_END_RADIUS)));
    }
    let shaft = min(SHAFT_HALF_WIDTH - abs(p.y), min(p.x - TIP_LENGTH * 0.5, glyph.extent - p.x));
    var head = load_head(p);
    if glyph.moment > 0.0 {
        head = max(head, load_head(p - vec2f(TIP_LENGTH, 0)));
    }
    return coverage(max(shaft, head));
}

@vertex
fn nodal_load_vertex(@builtin(vertex_index) index: u32, @location(0) point: vec3f,
                     @location(1) axis: vec3f, @location(2) moment: f32) -> LoadVertex {
    let direction = load_direction(axis);
    let extent = select(LOAD_FORCE_LENGTH, LOAD_MOMENT_LENGTH, moment > 0.0);
    // Place moments beyond the force so coincident components remain legible.
    let gap = RESTRAINT_RADIUS + moment * LOAD_FORCE_LENGTH;
    let tip = project(point) - direction.xy * (gap + select(0.0, LOAD_END_RADIUS, direction.z != 0.0));
    return load_quad(index, tip, direction, extent, moment);
}

@fragment
fn nodal_load_fragment(glyph: LoadVertex) -> @location(0) vec4f {
    let tint = select(LOAD_FORCE[view.palette], LOAD_MOMENT[view.palette], glyph.moment > 0.0);
    return vec4f(tint, load_alpha(glyph));
}
