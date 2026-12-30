struct LocalAxisVertex {
    @builtin(position) position: vec4f,
    @location(0) local: vec2f,
    @location(1) @interpolate(flat) extent: f32,
    @location(2) @interpolate(flat) axis: u32,
}

@vertex
fn local_axis_vertex(
    @builtin(vertex_index) index: u32,
    @location(0) origin: vec3f,
    @location(1) axis1: vec3f,
    @location(2) axis2: vec3f,
) -> LocalAxisVertex {
    let axis_index = index / 6u;
    var axis = axis1;
    if axis_index == 1u {
        axis = axis2;
    } else if axis_index == 2u {
        axis = cross(axis1, axis2);
    }

    let right = vec3f(view.xy.x, view.xy.z, view.z_phase.x);
    let down = vec3f(view.xy.y, view.xy.w, view.z_phase.y);
    let projected = vec2f(dot(axis, right), dot(axis, down));
    let span = length(projected);
    let extent = span * LOCAL_AXIS_LENGTH;
    if extent < TIP_LENGTH {
        return LocalAxisVertex(vec4f(0, 0, 0, 1), vec2f(0), 0.0, axis_index);
    }

    let dir = projected / span;
    let normal = vec2f(-dir.y, dir.x);
    let corners = array(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1),
                        vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
    let corner = corners[index % 6u];
    let midpoint = extent * 0.5;
    let local = vec2f(
        midpoint + corner.x * raster_extent(midpoint),
        corner.y * raster_extent(TIP_LENGTH * TIP_SLOPE),
    );
    let tip = project(origin) + dir * extent;
    let pixel = tip - dir * local.x + normal * local.y;
    return LocalAxisVertex(
        vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1),
        local,
        extent,
        axis_index,
    );
}

@fragment
fn local_axis_fragment(glyph: LocalAxisVertex) -> @location(0) vec4f {
    let p = glyph.local;
    let shaft = min(SHAFT_HALF_WIDTH - abs(p.y), min(p.x - TIP_LENGTH * 0.5, glyph.extent - p.x));
    let alpha = coverage(max(shaft, load_head(p)));
    var tint = LOCAL_AXIS_1[view.palette];
    if glyph.axis == 1u {
        tint = LOCAL_AXIS_2[view.palette];
    } else if glyph.axis == 2u {
        tint = LOCAL_AXIS_3[view.palette];
    }
    return vec4f(tint, alpha);
}
