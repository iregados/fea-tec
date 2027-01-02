use std::collections::HashSet;
use std::fmt::Write as _;

use iced::widget::{container, row, space, svg, text};
use iced::{Alignment, Color, Element, Fill, border};

use crate::core::theme::{colors, sizes, typography};
use crate::eng::section::{Polygon, SectionMesh};

/// Display the section drawing and meshing status.
pub(super) fn frame_section_drawing<'a>(
    handle: Option<svg::Handle>,
    mesh: Option<&SectionMesh>,
    loading: bool,
) -> Element<'a, ()> {
    let status = if loading {
        "Meshing…".to_owned()
    } else if let Some(mesh) = mesh {
        format!("{} triangles", mesh.triangles.len())
    } else {
        String::new()
    };

    let header = row![
        text("Section preview").size(typography::SUBTITLE),
        space::horizontal(),
        text(status).size(typography::SMALL).style(colors::muted),
    ]
    .align_y(Alignment::Center);

    let canvas: Element<'a, ()> = match handle {
        Some(handle) => container(svg(handle).width(Fill).height(Fill))
            .center(Fill)
            .padding(sizes::INSET)
            .into(),
        None => container(
            text("Select a section type and enter dimensions to preview.")
                .size(typography::SMALL)
                .style(colors::muted),
        )
        .center(Fill)
        .padding(sizes::INSET)
        .into(),
    };

    let frame = container(canvas)
        .width(Fill)
        .height(Fill)
        .style(|theme| {
            let palette = colors::get(theme);
            container::Style::default().background(palette.viewport).border(
                border::rounded(sizes::TOOL_RADIUS)
                    .width(sizes::DIVIDER)
                    .color(palette.line),
            )
        });

    iced::widget::column![header, frame]
        .spacing(sizes::NAV_GAP)
        .width(Fill)
        .height(Fill)
        .into()
}

/// Draw the outline, mesh and centroid in a common coordinate system.
pub(super) fn section_preview_svg(
    dark: bool,
    polygon: &Polygon,
    mesh: Option<&SectionMesh>,
    centroid: Option<[f64; 2]>,
) -> String {
    let palette = if dark { &colors::DARK } else { &colors::LIGHT };
    let size = f64::from(sizes::SECTION_PREVIEW_CANVAS);
    let margin = f64::from(sizes::SECTION_PREVIEW_MARGIN);

    let (min_x, max_x, min_y, max_y) = drawing_bounds(polygon, mesh);
    let span_x = (max_x - min_x).max(1e-9);
    let span_y = (max_y - min_y).max(1e-9);
    let draw_size = (size - 2.0 * margin).max(1.0);
    let scale = (draw_size / span_x).min(draw_size / span_y);

    let cx = 0.5 * (min_x + max_x);
    let cy = 0.5 * (min_y + max_y);
    let half = 0.5 * size;
    let map = |pt: [f64; 2]| -> (f64, f64) {
        (half + (pt[0] - cx) * scale, half - (pt[1] - cy) * scale)
    };

    let mut out = String::with_capacity(4096);
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}">"#
    );

    let (ox, oy) = map([0.0, 0.0]);
    let axis_color = svg_color(palette.line);
    let axis_w = sizes::SECTION_AXIS_STROKE;
    if (0.0..=size).contains(&oy) {
        let _ = writeln!(
            out,
            r#"<line x1="0" y1="{oy:.2}" x2="{size}" y2="{oy:.2}" stroke="{axis_color}" stroke-width="{axis_w}" stroke-dasharray="4 4"/>"#
        );
    }
    if (0.0..=size).contains(&ox) {
        let _ = writeln!(
            out,
            r#"<line x1="{ox:.2}" y1="0" x2="{ox:.2}" y2="{size}" stroke="{axis_color}" stroke-width="{axis_w}" stroke-dasharray="4 4"/>"#
        );
    }

    let mut path_data = String::new();
    append_ring(&mut path_data, &polygon.outer, &map);
    for hole in &polygon.holes {
        append_ring(&mut path_data, hole, &map);
    }
    let fill = svg_color(palette.section_fill);
    let _ = writeln!(
        out,
        r#"<path d="{path_data}" fill="{fill}" fill-rule="evenodd"/>"#
    );

    if let Some(mesh) = mesh {
        let mut edges = HashSet::with_capacity(mesh.triangles.len() * 2);
        let mut mesh_path = String::new();
        for &[i0, i1, i2] in &mesh.triangles {
            for (a, b) in [(i0, i1), (i1, i2), (i2, i0)] {
                let edge = if a < b { (a, b) } else { (b, a) };
                if edges.insert(edge) {
                    let (x0, y0) = map(mesh.vertices[edge.0]);
                    let (x1, y1) = map(mesh.vertices[edge.1]);
                    let _ = write!(mesh_path, "M{x0:.2},{y0:.2}L{x1:.2},{y1:.2}");
                }
            }
        }
        let mesh_color = svg_color(palette.section_mesh);
        let mesh_w = sizes::SECTION_MESH_STROKE;
        let _ = writeln!(
            out,
            r#"<path d="{mesh_path}" fill="none" stroke="{mesh_color}" stroke-width="{mesh_w}"/>"#
        );
    }

    let outline_color = svg_color(palette.accent);
    let outline_w = sizes::SECTION_OUTLINE_STROKE;
    let _ = writeln!(
        out,
        r#"<path d="{path_data}" fill="none" stroke="{outline_color}" stroke-width="{outline_w}" stroke-linejoin="round"/>"#
    );

    if let Some(c) = centroid {
        let (x, y) = map(c);
        let r = sizes::SECTION_CENTROID_RADIUS;
        let _ = writeln!(
            out,
            r#"<circle cx="{x:.2}" cy="{y:.2}" r="{r}" fill="{outline_color}"/>"#
        );
    }

    out.push_str("</svg>");
    out
}

/// Find the extents of the outline and mesh in model coordinates.
fn drawing_bounds(polygon: &Polygon, mesh: Option<&SectionMesh>) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    let points = polygon
        .outer
        .iter()
        .chain(mesh.into_iter().flat_map(|m| m.vertices.iter()));
    for &[x, y] in points {
        if x.is_finite() && y.is_finite() {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    if !min_x.is_finite() {
        return (-1.0, 1.0, -1.0, 1.0);
    }
    (min_x, max_x, min_y, max_y)
}

/// Append a closed polygon ring to the SVG path.
fn append_ring(out: &mut String, ring: &[[f64; 2]], map: &impl Fn([f64; 2]) -> (f64, f64)) {
    let Some((&first, rest)) = ring.split_first() else { return };
    let (x0, y0) = map(first);
    let _ = write!(out, "M{x0:.2},{y0:.2}");
    for &pt in rest {
        let (x, y) = map(pt);
        let _ = write!(out, "L{x:.2},{y:.2}");
    }
    out.push('Z');
}

/// Encode a theme color for an SVG attribute.
fn svg_color(color: Color) -> String {
    let [r, g, b, a] = color.into_rgba8();
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        let alpha = f32::from(a) / 255.0;
        format!("rgba({r},{g},{b},{alpha:.3})")
    }
}
