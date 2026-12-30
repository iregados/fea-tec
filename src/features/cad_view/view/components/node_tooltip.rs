use iced::advanced::renderer::Renderer as _;
use iced::advanced::text::{Paragraph as _, Renderer as _};
use iced::advanced::{Layout, Widget, layout, mouse, renderer, text, widget::Tree};
use iced::{Border, Fill, Font, Length, Point, Rectangle, Renderer, Size, Theme, alignment};

use super::ViewOptions;
use crate::core::theme::{colors, sizes, typography};

type Paragraph = <Renderer as text::Renderer>::Paragraph;

pub(super) struct NodeTooltip {
    screen: [f32; 2],
    paragraph: Paragraph,
}

impl NodeTooltip {
    pub(super) fn from_hover(options: &ViewOptions) -> Option<Self> {
        let view = options.deformed.as_ref()?;
        let pick = options.selection.draft.lock_ref().cursor?;
        let id = pick.node.filter(|_| options.visible.nodes)?;
        let [ux, uy, uz, rx, ry, rz] = *view.displacements.get(id)?;
        let nodes = options.geometry.nodes.lock_ref();
        let label = &nodes.get(id)?.label;
        let content = format!(
            "Node {label} · Global\n\
             Ux {ux:>12.5e} m\nUy {uy:>12.5e} m\nUz {uz:>12.5e} m\n\
             Rx {rx:>12.5e} rad\nRy {ry:>12.5e} rad\nRz {rz:>12.5e} rad"
        );
        let paragraph = Paragraph::with_text(text::Text {
            content: &content,
            bounds: Size::INFINITE,
            size: typography::SMALL.into(),
            line_height: text::LineHeight::Absolute(sizes::LABEL_LINE_HEIGHT.into()),
            font: Font::MONOSPACE,
            align_x: text::Alignment::Left,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        });
        Some(Self { screen: pick.screen, paragraph })
    }
}

impl Widget<(), Theme, Renderer> for NodeTooltip {
    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

    fn layout(&mut self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self, _: &Tree, renderer: &mut Renderer, theme: &Theme, _: &renderer::Style,
        layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else { return };
        let Some(cursor) = cursor.position_over(clip) else { return };
        let [x, y] = self.screen;
        let node = Point::new(bounds.center_x() + x, bounds.center_y() + y);
        if node.distance(cursor) > sizes::NODE_SNAP_RADIUS {
            return;
        }

        let pad = sizes::INSET;
        let place = |anchor: f32, start: f32, space: f32, extent: f32| {
            let after = anchor + pad;
            let last = start + (space - extent);
            if after <= last {
                after.max(start)
            } else {
                (anchor - pad - extent).clamp(start, last)
            }
        };
        let size = self.paragraph.min_bounds();
        let width = (size.width + pad * 2.0).min(clip.width);
        let height = (size.height + pad * 2.0).min(clip.height);
        let x = place(node.x, clip.x, clip.width, width);
        let y = place(node.y, clip.y, clip.height, height);
        let palette = colors::get(theme);
        renderer.fill_quad(renderer::Quad {
            bounds: Rectangle { x, y, width, height },
            border: Border {
                color: palette.line,
                width: sizes::DIVIDER,
                radius: sizes::TOOL_RADIUS.into(),
            },
            ..Default::default()
        }, palette.panel);
        renderer.fill_paragraph(&self.paragraph, Point::new(x + pad, y + pad), palette.text, clip);
    }
}
