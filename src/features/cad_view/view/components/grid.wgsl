@vertex
fn vertex(@builtin(vertex_index) index: u32) -> @builtin(position) vec4f {
    let corners = array(vec2f(-1, -1), vec2f(3, -1), vec2f(-1, 3));
    return vec4f(corners[index], 0, 1);
}

struct View {
    screen: vec4f,  // framebuffer center, scale, grid step
    origin: vec4f,  // projected origin, grid enabled, axes enabled
    xy: vec4f,      // projected unit X and Y
    z_phase: vec4f, // projected unit Z, grid phases
    viewport: vec4f, // logical width, height, pixels per model unit, box enabled
    selection: vec4f, // first and opposite corners in logical pixels
    cursor: vec2f, // resolved preview endpoint
    hover: vec2u, // node and frame instance indices
    frame: vec4f, // projected start, start set, cursor present
    palette: u32, // light (0) or dark (1)
    translation: vec2f, // logical pixel displacement of the preview quad
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(2) var<storage, read> node_positions: array<f32>;

fn node_pos(id: u32) -> vec3f {
    let base = id * 3u;
    return vec3f(node_positions[base], node_positions[base + 1u], node_positions[base + 2u]);
}

fn project(point: vec3f) -> vec2f {
    let projected = point.x * view.xy.xy + point.y * view.xy.zw + point.z * view.z_phase.xy;
    return view.origin.xy + projected * view.viewport.z;
}

// Include pixel centers up to half a framebuffer pixel outside the edge.
fn raster_extent(radius: f32) -> f32 {
    return radius + 0.5 / view.screen.z;
}

fn coverage(distance_inside: f32) -> f32 {
    return clamp(0.5 + distance_inside * view.screen.z, 0.0, 1.0);
}

struct ShellVertex {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) state: u32,
}

@vertex
fn shell_vertex(@location(0) point: vec3f, @builtin(instance_index) state: u32) -> ShellVertex {
    let pixel = project(point) + select(vec2f(0), view.translation, state == 3u);
    return ShellVertex(vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1), state);
}

fn shell_color(base: vec4f, state: u32) -> vec4f {
    if state == 0u { return base; }
    let tint = select(OBJECT_HOVER[view.palette], NODE_SELECTED[view.palette], state == 2u);
    return vec4f(tint, base.a);
}

@fragment
fn shell_fill(input: ShellVertex) -> @location(0) vec4f {
    return shell_color(SHELL_FILL[view.palette], input.state);
}

struct ShellEdgeVertex {
    @builtin(position) position: vec4f,
    @location(0) across: f32,
    @location(1) @interpolate(flat) state: u32,
}

@vertex
fn shell_edge_vertex(@builtin(vertex_index) index: u32, @location(0) edge: vec2u) -> ShellEdgeVertex {
    let corners = array(vec2f(0, -1), vec2f(1, -1), vec2f(0, 1),
                        vec2f(0, 1), vec2f(1, -1), vec2f(1, 1));
    let state = index / 6u;
    let a = project(node_pos(edge.x));
    let delta = project(node_pos(edge.y)) - a;
    let span = length(delta);
    if span == 0.0 {
        return ShellEdgeVertex(vec4f(0, 0, 0, 1), 0.0, state);
    }
    let normal = vec2f(-delta.y, delta.x) / span;
    let corner = corners[index % 6u];
    let across = corner.y * raster_extent(SHELL_EDGE_HALF_WIDTH);
    let pixel = a + corner.x * delta + normal * across + select(vec2f(0), view.translation, state == 3u);
    return ShellEdgeVertex(vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1), across, state);
}

@fragment
fn shell_edge_fragment(edge: ShellEdgeVertex) -> @location(0) vec4f {
    let color = shell_color(vec4f(SHELL_EDGE[view.palette], 1.0), edge.state);
    return vec4f(color.rgb, coverage(SHELL_EDGE_HALF_WIDTH - abs(edge.across)));
}

struct FrameVertex {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) tint: vec3f,
    @location(1) across: f32,
}

@vertex
fn frame_vertex(@builtin(vertex_index) index: u32, @builtin(instance_index) instance: u32,
                @location(0) start: vec3f,
                @location(1) end: vec3f, @location(2) selected: u32) -> FrameVertex {
    let base = select(FRAME[view.palette], OBJECT_HOVER[view.palette], instance == view.hover.y);
    let tint = select(base, NODE_SELECTED[view.palette], selected != 0u);
    if index >= 6u && selected == 0u {
        return FrameVertex(vec4f(0, 0, 0, 1), tint, 0.0);
    }
    return frame_quad(index, start, end, tint);
}

@vertex
fn frame_diagram_vertex(@builtin(vertex_index) index: u32,
                         @location(0) start: vec3f, @location(1) end: vec3f) -> FrameVertex {
    return frame_quad(index, start, end, INTERNAL_FORCE[view.palette]);
}

fn frame_quad(index: u32, start: vec3f, end: vec3f, tint: vec3f) -> FrameVertex {
    let corners = array(vec2f(0, -1), vec2f(1, -1), vec2f(0, 1),
                        vec2f(0, 1), vec2f(1, -1), vec2f(1, 1));
    let a = project(start);
    let delta = project(end) - a;
    let span = length(delta);
    let preview = index >= 6u;
    if span == 0.0 {
        return FrameVertex(vec4f(0, 0, 0, 1), tint, 0.0);
    }
    let normal = vec2f(-delta.y, delta.x) / span;
    let corner = corners[index % 6u];
    let across = corner.y * raster_extent(FRAME_HALF_WIDTH);
    let pixel = a + corner.x * delta + normal * across + select(vec2f(0), view.translation, preview);
    return FrameVertex(vec4f(pixel * vec2f(2, -2) / view.viewport.xy, 0, 1),
                       select(tint, OBJECT_HOVER[view.palette], preview), across);
}

@fragment
fn frame_fragment(frame: FrameVertex) -> @location(0) vec4f {
    return vec4f(frame.tint, coverage(FRAME_HALF_WIDTH - abs(frame.across)));
}

struct Marker {
    @builtin(position) position: vec4f,
    @location(0) offset: vec2f,
    @location(1) @interpolate(flat) tint: vec3f,
}

@vertex
fn node_vertex(@builtin(vertex_index) index: u32, @builtin(instance_index) instance: u32,
               @location(0) point: vec3f,
               @location(1) selected: u32) -> Marker {
    let corners = array(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1),
                        vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
    let preview = index >= 6u;
    if preview && selected == 0u {
        return Marker(vec4f(0, 0, 0, 1), vec2f(0), vec3f(0));
    }
    let offset = corners[index % 6u] * raster_extent(NODE_RADIUS);
    let pixel = project(point) + offset + select(vec2f(0), view.translation, preview);
    let clip = pixel * vec2f(2, -2) / view.viewport.xy;
    let base = select(NODE[view.palette], OBJECT_HOVER[view.palette], instance == view.hover.x);
    let tint = select(base, NODE_SELECTED[view.palette], selected != 0u);
    return Marker(vec4f(clip, 0, 1), offset, select(tint, OBJECT_HOVER[view.palette], preview));
}

@fragment
fn node_fragment(marker: Marker) -> @location(0) vec4f {
    let radius = length(marker.offset);
    let alpha = coverage(NODE_RADIUS - radius);
    let inner = NODE_RADIUS - NODE_BORDER;
    let fill = 1.0 - smoothstep(inner - NODE_FEATHER, inner, radius);
    return vec4f(mix(NODE_OUTLINE[view.palette], marker.tint, fill), alpha);
}

fn cross2(a: vec2f, b: vec2f) -> f32 {
    return a.x * b.y - a.y * b.x;
}

// Fade subpixel grid families as the XY plane turns edge-on.
fn grid(p: vec2f, axis: vec2f, phase: f32, area: f32) -> vec2f {
    let len = max(length(axis), 0.00001);
    let step = max(area / len, 0.001) * vec2f(1.0, GRID_INTERVAL);
    let offset = (cross2(axis, p) - phase) / len;
    let d = abs(fract(vec2f(offset) / step + vec2f(0.5)) - vec2f(0.5)) * step;
    let coverage = clamp((vec2f(GRID_HALF_WIDTH) - d) * view.screen.z + vec2f(0.5), vec2f(0), vec2f(1));
    return coverage * smoothstep(vec2f(GRID_FADE_START), vec2f(GRID_FADE_END), step);
}

fn stroke(p: vec2f, a: vec2f, b: vec2f) -> f32 {
    let v = b - a;
    let t = clamp(dot(p - a, v) / dot(v, v), 0.0, 1.0);
    return length(p - a - t * v);
}

fn letter(p: vec2f, index: u32) -> f32 {
    let a = -LABEL_HALF_SIZE;
    let b = vec2f(LABEL_HALF_SIZE.x, -LABEL_HALF_SIZE.y);
    if index == 0u {
        return min(stroke(p, a, -a), stroke(p, b, -b));
    }
    if index == 1u {
        let fork = stroke(vec2f(abs(p.x), p.y), b, vec2f(0));
        return min(fork, stroke(p, vec2f(0), vec2f(0, LABEL_HALF_SIZE.y)));
    }
    return min(stroke(p, b, -b), stroke(vec2f(p.x, -abs(p.y)), a, b));
}

fn arrow(p: vec2f, axis: vec2f, index: u32) -> f32 {
    let size = length(axis) * AXIS_LENGTH;
    if size < TIP_LENGTH {
        return 0.0;
    }
    let dir = normalize(axis);
    let along = dot(p, dir);
    let across = abs(cross2(dir, p));
    let shaft = max(across - SHAFT_HALF_WIDTH, max(-along, along - size + TIP_LENGTH * 0.75));
    let tip = max(across + TIP_SLOPE * (along - size), size - TIP_LENGTH - along);
    let label = letter(p - dir * (size + LABEL_OFFSET), index) - LABEL_HALF_STROKE;
    return clamp(0.5 - min(label, min(shaft, tip)) * view.screen.z, 0.0, 1.0);
}

fn frame_start_ring(color: vec3f, p: vec2f) -> vec3f {
    let ring = abs(length(p - view.frame.xy) - NODE_SNAP_RADIUS);
    return mix(color, NODE_SELECTED[view.palette], coverage(GRIP_HALF_WIDTH - ring));
}

@fragment
fn fragment(@builtin(position) position: vec4f) -> @location(0) vec4f {
    let p = (position.xy - view.screen.xy) / view.screen.z;
    let x = view.xy.xy;
    let y = view.xy.zw;
    var color = BACKGROUND[view.palette];
    if view.origin.z > 0.0 {
        let area = abs(cross2(x, y)) * view.screen.w;
        let lines = max(grid(p, x, view.z_phase.z, area), grid(p, y, view.z_phase.w, area));
        color = mix(color, GRID_MINOR[view.palette], lines.x);
        color = mix(color, GRID_MAJOR[view.palette], lines.y);
    }
    let q = p - view.origin.xy;
    if view.origin.w > 0.0 && length(q) < AXIS_LENGTH + LABEL_OFFSET + 2.0 * length(LABEL_HALF_SIZE) {
        color = mix(color, AXIS_X[view.palette], arrow(q, x, 0u));
        color = mix(color, AXIS_Y[view.palette], arrow(q, y, 1u));
        color = mix(color, AXIS_Z[view.palette], arrow(q, view.z_phase.xy, 2u));
        color = mix(color, ORIGIN[view.palette], clamp(0.5 + (ORIGIN_RADIUS - length(q)) * view.screen.z, 0.0, 1.0));
    }
    if view.viewport.w > 0.0 {
        let a = view.selection.xy;
        let b = view.selection.zw;
        let d = abs(p - (a + b) * 0.5) - abs(a - b) * 0.5;
        let edge = max(d.x, d.y);
        let crossing = b.x < a.x;
        let tint = select(WINDOW_TINT[view.palette], CROSSING_TINT[view.palette], crossing);
        if edge < 0.0 {
            color = mix(color, tint, SELECTION_OPACITY);
        }
        if abs(edge) < SELECTION_HALF_WIDTH && (!crossing || fract((p.x + p.y) / DASH_PERIOD) < DASH_FRACTION) {
            color = tint;
        }
    }
    if view.frame.z > 0.0 {
        let a = view.frame.xy;
        let b = view.cursor;
        if view.frame.w > 0.0 && any(a != b) {
            let alpha = coverage(FRAME_HALF_WIDTH - stroke(p, a, b));
            color = mix(color, NODE[view.palette], alpha);
        }
        color = frame_start_ring(color, p);
    }
    return vec4f(color, 1.0);
}
