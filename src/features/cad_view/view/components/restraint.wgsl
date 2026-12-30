struct RestraintMarker {
    @builtin(position) position: vec4f,
    @location(0) offset: vec2f,
    @location(1) @interpolate(flat) mask: u32,
}

@vertex
fn restraint_vertex(@builtin(vertex_index) index: u32, @location(0) point: vec3f,
                    @location(1) mask: u32) -> RestraintMarker {
    let corners = array(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1),
                        vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
    let offset = corners[index] * raster_extent(RESTRAINT_RADIUS);
    let clip = (project(point) + offset) * vec2f(2, -2) / view.viewport.xy;
    return RestraintMarker(vec4f(clip, 0, 1), offset, mask);
}

@fragment
fn restraint_fragment(marker: RestraintMarker) -> @location(0) vec4f {
    // Fold into one quadrant. The nearest face and spoke share the same diagonal.
    let p = abs(marker.offset);
    let cos30 = sqrt(3.0) * 0.5;
    let diagonal = cos30 * p.x - 0.5 * p.y;
    let edge = cos30 * RESTRAINT_RADIUS - (p.y + max(diagonal, 0.0));
    let spoke = min(p.y, abs(diagonal));

    // Screen Y increases downwards. Clockwise from the top: U1 U2 U3 R1 R2 R3.
    let lower = marker.offset.y > 0.0;
    let side = select(select(5u, 4u, lower), select(1u, 2u, lower), marker.offset.x > 0.0);
    let sector = select(select(0u, 3u, lower), side, diagonal > 0.0);
    let locked = (marker.mask & (1u << sector)) != 0u;
    let fill = select(RESTRAINT_FREE[view.palette], RESTRAINT_FIXED[view.palette], locked);
    let inside = min(edge - RESTRAINT_STROKE, spoke - 0.5 * RESTRAINT_STROKE);
    var color = mix(RESTRAINT_LINE[view.palette], fill, coverage(inside));
    if view.frame.z > 0.0 {
        color = frame_start_ring(color, (marker.position.xy - view.screen.xy) / view.screen.z);
    }
    return vec4f(color, coverage(edge));
}
