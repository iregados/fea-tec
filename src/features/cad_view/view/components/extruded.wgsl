@group(0) @binding(8) var extruded_tex: texture_2d<f32>;
@group(0) @binding(9) var extruded_sampler: sampler;

struct ExtrudedVertex {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) color: vec3f,
}

fn extruded_point(point: vec3f, normal: vec3f, color: vec3f) -> ExtrudedVertex {
    // Each triangle has one face normal, so lighting is constant across its pixels.
    let right = vec3f(view.xy.x, view.xy.z, view.z_phase.x);
    let down = vec3f(view.xy.y, view.xy.w, view.z_phase.y);
    let forward = cross(down, right);
    let light_dir = normalize(forward * 0.75 + right * 0.35 - down * 0.55);
    let diffuse = max(dot(normalize(normal), light_dir), 0.0);
    let shade = EXTRUDED_AMBIENT + (1.0 - EXTRUDED_AMBIENT) * diffuse;
    return ExtrudedVertex(
        vec4f(project(point) * vec2f(2.0, -2.0) / view.viewport.xy, 0.0, 1.0),
        color * shade,
    );
}

@vertex
fn extruded_vertex(
    @location(0) local_pos: vec3f,
    @location(1) local_normal: vec3f,
    @location(2) first: vec3u,
    @location(3) second: vec3u,
    @location(4) direction: vec3f,
) -> ExtrudedVertex {
    // The template kind is constant across the entire instanced draw.
    if local_pos.x == 2.0 {
        let ids = vec4u(first, second.x);
        let point = node_pos(ids[u32(local_pos.y)]) + direction * local_pos.z;
        var normal = direction * local_normal.x;
        if local_normal.x == 0.0 {
            let a = node_pos(ids[u32(local_normal.y)]);
            let b = node_pos(ids[u32(local_normal.z)]);
            // Triangles collapse the fourth corner onto the third.
            normal = select(cross(b - a, direction), direction, all(a == b));
        }
        return extruded_point(point, normal, SHELL_FILL[view.palette].rgb);
    }
    let start = bitcast<vec3f>(first);
    let end = bitcast<vec3f>(second);
    let axis2 = direction;
    let delta = end - start;
    let axis1 = normalize(delta);
    let axis3 = cross(axis1, axis2);
    let world_pos = start + delta * local_pos.x + axis2 * local_pos.y + axis3 * local_pos.z;
    let world_normal = axis1 * local_normal.x + axis2 * local_normal.y + axis3 * local_normal.z;
    return extruded_point(world_pos, world_normal, EXTRUDED_FRAME[view.palette]);
}

@fragment
fn extruded_fragment(v: ExtrudedVertex) -> @location(0) vec4f {
    return vec4f(v.color * EXTRUDED_OPACITY, EXTRUDED_OPACITY);
}

@fragment
fn extruded_blit_fragment(@location(0) uv: vec2f) -> @location(0) vec4f {
    return textureSample(extruded_tex, extruded_sampler, uv);
}
