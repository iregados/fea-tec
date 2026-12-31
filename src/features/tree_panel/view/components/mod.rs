mod geometry;
mod references;

use iced::widget::{column, container, text};
use iced::{Element, Fill};

use super::super::domain::{format_frame_load, format_node_load, format_shell_load};
use super::view_model::{Branch, Message, ViewModel};
use crate::core::DefinitionAction;
use crate::core::components::{TreeNode, panel, tree, tree_action};
use crate::core::theme::{colors, sizes, typography};
use crate::models::geometry::{Frame, FrameId, Node, NodeId, Shell, ShellId};
use crate::models::load::LoadCase;
use crate::models::assignments::Restraint;
use crate::models::definitions::frame_section::{FrameSection, FrameSectionShape};
use crate::models::selection::Object;
use crate::models::state::{ModelState, WindowState};
use crate::models::utils::EntityStore;

type Row<'a> = TreeNode<'a, Branch, Message>;

struct Objects<'a> {
    nodes: &'a EntityStore<NodeId, Node>,
    frames: &'a EntityStore<FrameId, Frame>,
    shells: &'a EntityStore<ShellId, Shell>,
}

fn reference<'a>(object: Object, label: String) -> Row<'a> {
    Row {
        id: Some(Branch::Reference(object)),
        skipped: (0, 0),
        label,
        count: None,
        expanded: None,
        trailing: None,
        children: Vec::new(),
    }
}

fn detail<'a>(label: String) -> Row<'a> {
    Row {
        id: None,
        skipped: (0, 0),
        label,
        count: None,
        expanded: None,
        trailing: None,
        children: Vec::new(),
    }
}

fn branch<'a>(
    model: &ViewModel,
    id: Branch,
    label: String,
    build: impl FnOnce() -> Vec<Row<'a>>,
) -> Row<'a> {
    let expanded = model.expanded(&id);
    Row {
        id: Some(id),
        skipped: (0, 0),
        label,
        count: None,
        expanded: Some(expanded),
        trailing: None,
        children: if expanded { build() } else { Vec::new() },
    }
}

fn group<'a>(
    model: &ViewModel,
    id: Branch,
    name: &str,
    count: usize,
    build: impl FnOnce() -> Vec<Row<'a>>,
) -> Row<'a> {
    let mut row = if count == 0 {
        detail(name.into())
    } else {
        branch(model, id, name.into(), build)
    };
    row.count = Some(count);
    row
}

fn group_with_add<'a>(
    model: &ViewModel,
    id: Branch,
    name: &str,
    count: usize,
    on_add: impl Fn() -> Message + 'a,
    build: impl FnOnce() -> Vec<Row<'a>>,
) -> Row<'a> {
    let mut row = group(model, id, name, count, build);
    row.trailing = Some(tree_action("+", on_add));
    row
}

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    state: &ModelState,
    window: WindowState,
) -> Element<'a, Message> {
    let groups = {
        let nodes = &state.geometry.nodes;
        let frames = &state.geometry.frames;
        let shells = &state.geometry.shells;
        let objects = Objects { nodes, frames, shells };
        let restraints = &state.assignments.restraints;
        let page = (window.height / sizes::TREE_ROW_HEIGHT).ceil() as usize;
        let first = model.first_row();
        let buffer = page / 2;
        let visible = first.saturating_sub(buffer)..first + page + buffer;
        let [node_group, frame_group, shell_group] =
            geometry::groups(model, state, &objects, restraints, &visible);
        let materials = &state.definitions.materials;
        let sections = &state.definitions.frame_sections;
        let shell_sections = &state.definitions.shell_sections;
        let loads = &state.assignments.loads;
        let mut groups = vec![
            node_group,
            frame_group,
            shell_group,
            group(model, Branch::Restraints, "Restraints", restraints.len(), Vec::new),
            group_with_add(
                model,
                Branch::Materials,
                "Materials",
                materials.len(),
                || Message::OpenDefinition(DefinitionAction::AddMaterial),
                || {
                    materials
                        .iter_sorted()
                        .into_iter()
                        .map(|(id, m)| {
                            let mut row = branch(model, Branch::Material(id), m.name.clone(), || {
                                vec![
                                    detail(format!("E  {} MPa", m.young)),
                                    detail(format!("ν  {}", m.poisson)),
                                    detail(format!("G  {:.6} MPa", m.shear)),
                                    detail(format!("γ  {} kN/m³", m.gamma)),
                                ]
                            });
                            row.trailing = Some(tree_action("✎", move || {
                                Message::OpenDefinition(DefinitionAction::EditMaterial(id))
                            }));
                            row
                        })
                        .collect()
                },
            ),
            group_with_add(
                model,
                Branch::FrameSections,
                "Frame sections",
                sections.len(),
                || Message::OpenDefinition(DefinitionAction::AddFrameSection),
                || {
                    sections
                        .iter_sorted()
                        .into_iter()
                        .map(|(id, s)| {
                            let mut row =
                                branch(model, Branch::FrameSection(id), s.name.clone(), || frame_section(s));
                            row.trailing = Some(tree_action("✎", move || {
                                Message::OpenDefinition(DefinitionAction::EditFrameSection(id))
                            }));
                            row
                        })
                        .collect()
                },
            ),
            group_with_add(
                model,
                Branch::ShellSections,
                "Shell sections",
                shell_sections.len(),
                || Message::OpenDefinition(DefinitionAction::AddShellSection),
                || shell_sections.iter_sorted().into_iter().map(|(id, s)| {
                    let mut row = branch(model, Branch::ShellSection(id), s.name.clone(), || {
                        vec![detail(format!("Thickness  {} m", s.thickness))]
                    });
                    row.trailing = Some(tree_action("✎", move || {
                        Message::OpenDefinition(DefinitionAction::EditShellSection(id))
                    }));
                    row
                }).collect(),
            ),
            group_with_add(
                model,
                Branch::Cases,
                "Load cases",
                loads.len(),
                || Message::OpenDefinition(DefinitionAction::AddLoad),
                || {
                    loads
                        .iter_sorted()
                        .into_iter()
                        .map(|(id, case)| {
                            let mut row = branch(model, Branch::Case(id), case.name.clone(), || {
                                case_rows(model, case)
                            });
                            row.trailing = Some(tree_action("✎", move || {
                                Message::OpenDefinition(DefinitionAction::EditLoad(id))
                            }));
                            row
                        })
                        .collect()
                },
            ),
        ];
        references::fill(&mut groups, visible, model, &objects, restraints, loads, state.revision);
        groups
    };
    let nodes = &state.selection.nodes;
    let frames = &state.selection.frames;
    let shells = &state.selection.shells;
    let content = tree(
        groups,
        |id| match id {
            Branch::Geometry(Object::Node(i)) => nodes.binary_search(i).is_ok(),
            Branch::Geometry(Object::Frame(i)) => frames.binary_search(i).is_ok(),
            Branch::Geometry(Object::Shell(i)) => shells.binary_search(i).is_ok(),
            _ => false,
        },
        |id| match id {
            Branch::Geometry(Object::Node(object))
            | Branch::Reference(Object::Node(object)) => Message::SelectObject(Object::Node(*object)),
            Branch::Geometry(Object::Frame(object))
            | Branch::Reference(Object::Frame(object)) => Message::SelectObject(Object::Frame(*object)),
            Branch::Geometry(Object::Shell(object))
            | Branch::Reference(Object::Shell(object)) => Message::SelectObject(Object::Shell(*object)),
            _ => Message::ToggleBranch(id.clone()),
        },
        Message::ToggleBranch,
        Message::ScrollTo,
    );
    let header = container(text("Model Tree").size(typography::SUBTITLE).font(typography::PANEL_HEADER))
        .width(Fill)
        .padding(sizes::SIDEBAR_PADDING)
        .style(|theme| container::Style::default().background(colors::get(theme).tool_hover));
    panel(column![header, container(content).padding(sizes::SIDEBAR_PADDING)])
        .height(Fill)
        .width(Fill)
        .into()
}

fn case_rows<'a>(model: &ViewModel, case: &LoadCase) -> Vec<Row<'a>> {
    let node_loads = Branch::NodeLoads(case.id);
    let frame = Branch::FrameLoads(case.id);
    let shell = Branch::ShellLoads(case.id);
    vec![
        detail(format!("Type  {}", case.kind)),
        detail(format!("Self-weight factor  {}", case.self_weight_factor)),
        group(model, node_loads, "Node loads", case.node_loads.len(), Vec::new),
        group(model, frame, "Frame loads", case.frame_loads.len(), Vec::new),
        group(model, shell, "Shell loads", case.shell_loads.len(), Vec::new),
    ]
}

fn frame_section<'a>(s: &FrameSection) -> Vec<Row<'a>> {
    let shape = match s.geometry.shape() {
        FrameSectionShape::Rectangular { width, height } => {
            format!("Rectangle  {width} × {height} m")
        }
        FrameSectionShape::Circular { diameter } => format!("Circle  Ø {diameter} m"),
        FrameSectionShape::TSection {
            flange_width,
            height,
            flange_thickness,
            web_thickness,
        } => {
            format!("T  {flange_width} × {height} m (tf {flange_thickness}, tw {web_thickness})")
        }
        FrameSectionShape::ISection {
            top_flange_width,
            bottom_flange_width,
            height,
            top_flange_thickness,
            bottom_flange_thickness,
            web_thickness,
        } => {
            format!("I  {top_flange_width}/{bottom_flange_width} × {height} m (tf {top_flange_thickness}/{bottom_flange_thickness}, tw {web_thickness})")
        }
        FrameSectionShape::HollowCircular {
            outer_diameter,
            wall_thickness,
        } => format!("Hollow circle  Ø {outer_diameter} × {wall_thickness} m"),
        FrameSectionShape::HollowRectangular {
            width,
            height,
            flange_thickness,
            web_thickness,
        } => format!(
            "Hollow rectangle  {width} × {height} m (tf {flange_thickness}, tw {web_thickness})"
        ),
    };
    let p = s.geometry.properties();
    vec![
        detail(shape),
        detail(format!("Area  {:.5e} m²", p.area)),
        detail(format!(
            "Centroid (2, 3)  {:.5e}, {:.5e} m",
            p.centroid[0], p.centroid[1]
        )),
        detail(format!("As2  {:.5e} m²", p.shear_area_2)),
        detail(format!("As3  {:.5e} m²", p.shear_area_3)),
        detail(format!("I22  {:.5e} m⁴", p.i22)),
        detail(format!("I33  {:.5e} m⁴", p.i33)),
        detail(format!("I23  {:.5e} m⁴", p.i23)),
        detail(format!("Principal I max  {:.5e} m⁴", p.principal[0])),
        detail(format!("Principal I min  {:.5e} m⁴", p.principal[1])),
        detail(format!(
            "Principal angle  {:.5}°",
            p.principal_angle_rad.to_degrees()
        )),
        detail(format!("r2  {:.5e} m", p.radii_of_gyration[0])),
        detail(format!("r3  {:.5e} m", p.radii_of_gyration[1])),
        detail(format!("J  {:.5e} m⁴", p.torsion_constant)),
        detail(format!(
            "Mesh  {} nodes · {} elements",
            s.geometry.mesh().vertices.len(),
            s.geometry.mesh().triangles.len()
        )),
    ]
}
