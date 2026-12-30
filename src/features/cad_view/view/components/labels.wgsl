@group(0) @binding(1) var glyph_atlas: texture_2d<f32>;

struct LabelVertex {
    @builtin(position) position: vec4f,
    @location(0) texel: vec2f,
    @location(1) @interpolate(flat) tint: vec3f,
}

@vertex
fn label_vertex(@builtin(vertex_index) index: u32,
                @location(0) anchor: vec3f, @location(1) offset: vec2f,
                @location(2) rect: vec4u, @location(3) row: u32) -> LabelVertex {
    let center = project(anchor);
    let half_size = view.viewport.xy * 0.5;
    if any(center < -half_size) || any(center >= half_size) {
        return LabelVertex(vec4f(0, 0, 0, 1), vec2f(0), vec3f(0));
    }
    let corner = vec2f(f32(index & 1u), f32(index >> 1u)) * vec2f(rect.zw);
    // Align glyph edges to physical pixels, including the widget's framebuffer origin.
    let pixel = round(view.screen.xy + center * view.screen.z + offset) + corner;
    let ndc = (pixel - view.screen.xy) * vec2f(1, -1) / (half_size * view.screen.z);
    let tint = select(LABEL_TEXT[view.palette], LABEL_VALUE[view.palette], row != 0u);
    return LabelVertex(vec4f(ndc, 0, 1), vec2f(rect.xy) + corner, tint);
}

@fragment
fn label_fragment(input: LabelVertex) -> @location(0) vec4f {
    return vec4f(input.tint, textureLoad(glyph_atlas, vec2i(input.texel), 0).r);
}
