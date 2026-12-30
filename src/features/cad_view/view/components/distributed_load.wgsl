fn load_line(index: u32, start: vec2f, delta: vec2f) -> LoadVertex {
    let span = length(delta);
    if span == 0.0 {
        return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, -1.0);
    }
    let corners = array(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1),
                        vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
    let corner = corners[index];
    let along = delta / span;
    let normal = vec2f(-along.y, along.x);
    let midpoint = span * 0.5;
    let local = vec2f(midpoint + corner.x * raster_extent(midpoint),
                      corner.y * raster_extent(SHAFT_HALF_WIDTH));
    let pixel = start + along * local.x + normal * local.y;
    return LoadVertex(vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1),
                      local, span, 0.0, -1.0);
}

@vertex
fn frame_load_vertex(@builtin(vertex_index) index: u32, @location(0) start: vec3f,
                     @location(1) end: vec3f, @location(2) axis: vec3f,
                     @location(3) lane: f32) -> LoadVertex {
    let quad = index / 6u;
    let local = index % 6u;
    let a = project(start);
    let b = project(end);
    let delta = b - a;
    let span = length(delta);
    if span == 0.0 {
        return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, 0.0);
    }
    let direction = load_direction(axis);
    let along = delta / span;
    let axial = direction.z == 0.0 && abs(dot(direction.xy, along)) > 1.0 - LOAD_AXIAL_THRESHOLD;
    let count = clamp(u32(floor(span / LOAD_BEAM_SPACING)) + 1u, 2u, 5u);

    if direction.z != 0.0 || axial {
        if quad >= count {
            return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, 0.0);
        }
        let normal = vec2f(-along.y, along.x);
        let offset = normal * ((lane + 1.0) * LOAD_LANE_SPACING);
        let t = (f32(quad) + 0.5) / f32(count);
        let anchor = mix(a, b, t) + offset;
        let tip = select(anchor, anchor + direction.xy * (LOAD_BEAM_LENGTH * 0.5), axial);
        return load_quad(local, tip, direction, LOAD_BEAM_LENGTH, 0.0);
    }

    let lane_offset = lane * LOAD_LANE_SPACING;
    if quad < 5u {
        if quad >= count {
            return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, 0.0);
        }
        let t = f32(quad) / f32(count - 1u);
        let tip = mix(a, b, t) - direction.xy * lane_offset;
        return load_quad(local, tip, direction, LOAD_BEAM_LENGTH, 0.0);
    }
    let tail = -direction.xy * (lane_offset + LOAD_BEAM_LENGTH);
    if quad == 5u {
        return load_line(local, a + tail, delta);
    }
    if lane > 0.0 {
        let end_point = select(b, a, quad == 6u);
        return load_line(local, end_point, -direction.xy * lane_offset);
    }
    return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, -1.0);
}

fn shell_load_gap_squared(a: vec2f, b: vec2f) -> f32 {
    let d = a - b;
    return dot(d, d);
}

@vertex
fn shell_load_vertex(@builtin(vertex_index) index: u32,
                     @location(0) c0: vec3f, @location(1) c1: vec3f,
                     @location(2) c2: vec3f, @location(3) c3: vec3f,
                     @location(4) axis: vec3f) -> LoadVertex {
    let quad = index / 6u;
    let local = index % 6u;
    let is_tri = all(c2 == c3);
    if is_tri && quad == 3u {
        return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, 0.0);
    }
    let p0 = project(c0);
    let p1 = project(c1);
    let p2 = project(c2);
    let p3 = project(c3);
    let center = select((p0 + p1 + p2 + p3) * 0.25, (p0 + p1 + p2) / 3.0, is_tri);
    let q0 = mix(p0, center, LOAD_SHELL_INSET);
    let q1 = mix(p1, center, LOAD_SHELL_INSET);
    let q2 = mix(p2, center, LOAD_SHELL_INSET);
    let q3 = mix(p3, center, LOAD_SHELL_INSET);
    let min_gap = LOAD_SHELL_SPACING * LOAD_SHELL_SPACING;
    let spread = shell_load_gap_squared(q0, q1) >= min_gap
        && shell_load_gap_squared(q1, q2) >= min_gap
        && (is_tri || (shell_load_gap_squared(q2, q3) >= min_gap
                       && shell_load_gap_squared(q3, q0) >= min_gap));
    if !spread && quad > 0u {
        return LoadVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, 0.0, 0.0);
    }
    var anchor = center;
    if spread {
        if quad == 0u { anchor = q0; }
        else if quad == 1u { anchor = q1; }
        else if quad == 2u { anchor = q2; }
        else { anchor = q3; }
    }
    let direction = load_direction(axis);
    return load_quad(local, anchor, direction, LOAD_BEAM_LENGTH, 0.0);
}

@fragment
fn distributed_load_fragment(glyph: LoadVertex) -> @location(0) vec4f {
    let line_alpha = coverage(min(
        SHAFT_HALF_WIDTH - abs(glyph.local.y),
        min(glyph.local.x, glyph.extent - glyph.local.x),
    ));
    let alpha = select(load_alpha(glyph), line_alpha, glyph.moment < 0.0);
    return vec4f(LOAD_DISTRIBUTED[view.palette], alpha);
}
