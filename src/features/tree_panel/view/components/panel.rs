use iced::widget::{column, container, text};
use iced::{Element, Fill};

use super::super::view_model::{Branch, Message, ViewModel};
use super::geometry::geometry_groups;
use super::references::fill_reference_branches;
use crate::app::state::{FrameSection, LoadCase, ModelState, Object};
use crate::core::DefinitionAction;
use crate::core::components::{TreeNode, panel, tree, tree_action};
use crate::core::theme::{colors, sizes, typography};

pub(super) type Row<'a> = TreeNode<'a, Branch, Message>;

/// Build a selectable leaf row referencing a geometry object.
pub(super) fn reference_row<'a>(object: Object, label: String) -> Row<'a> {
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

/// Build a non-interactive read-only detail row.
pub(super) fn detail_row<'a>(label: String) -> Row<'a> {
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

/// Build an expandable branch row whose children are built only when expanded.
pub(super) fn branch_row<'a>(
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

/// Build a top-level or sub-group row with an item count badge.
pub(super) fn group_row<'a>(
    model: &ViewModel,
    id: Branch,
    name: &str,
    count: usize,
    build: impl FnOnce() -> Vec<Row<'a>>,
) -> Row<'a> {
    let mut row = if count == 0 {
        detail_row(name.into())
    } else {
        branch_row(model, id, name.into(), build)
    };
    row.count = Some(count);
    row
}

/// Build a group row with a trailing `+` action button.
fn group_row_with_add<'a>(
    model: &ViewModel,
    id: Branch,
    name: &str,
    count: usize,
    on_add: impl Fn() -> Message + 'a,
    build: impl FnOnce() -> Vec<Row<'a>>,
) -> Row<'a> {
    let mut row = group_row(model, id, name, count, build);
    row.trailing = Some(tree_action("+", on_add));
    row
}

/// Render the Model Tree sidebar panel.
pub(crate) fn view<'a>(
    model: &'a ViewModel,
    state: &ModelState,
    window_height: f32,
) -> Element<'a, Message> {
    let groups = {
        let page = (window_height / sizes::TREE_ROW_HEIGHT).ceil() as usize;
        let first = model.first_row();
        let buffer = page / 2;
        let visible = first.saturating_sub(buffer)..first + page + buffer;
        let [node_group, frame_group, shell_group] = geometry_groups(model, state, &visible);
        let materials = &state.definitions.materials;
        let sections = &state.definitions.frame_sections;
        let shell_sections = &state.definitions.shell_sections;
        let loads = &state.assignments.loads;
        let mut groups = vec![
            node_group,
            frame_group,
            shell_group,
            group_row(
                model,
                Branch::Restraints,
                "Restraints",
                state.assignments.restraints.len(),
                Vec::new,
            ),
            group_row_with_add(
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
                            let mut row =
                                branch_row(model, Branch::Material(id), m.name.clone(), || {
                                    vec![
                                        detail_row(format!("E  {} MPa", m.young)),
                                        detail_row(format!("ν  {}", m.poisson)),
                                        detail_row(format!("G  {:.6} MPa", m.shear)),
                                        detail_row(format!("γ  {} kN/m³", m.gamma)),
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
            group_row_with_add(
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
                                branch_row(model, Branch::FrameSection(id), s.name.clone(), || {
                                    frame_section_rows(state, s)
                                });
                            row.trailing = Some(tree_action("✎", move || {
                                Message::OpenDefinition(DefinitionAction::EditFrameSection(id))
                            }));
                            row
                        })
                        .collect()
                },
            ),
            group_row_with_add(
                model,
                Branch::ShellSections,
                "Shell sections",
                shell_sections.len(),
                || Message::OpenDefinition(DefinitionAction::AddShellSection),
                || {
                    shell_sections
                        .iter_sorted()
                        .into_iter()
                        .map(|(id, s)| {
                            let mut row =
                                branch_row(model, Branch::ShellSection(id), s.name.clone(), || {
                                    vec![detail_row(format!("Thickness  {} m", s.thickness))]
                                });
                            row.trailing = Some(tree_action("✎", move || {
                                Message::OpenDefinition(DefinitionAction::EditShellSection(id))
                            }));
                            row
                        })
                        .collect()
                },
            ),
            group_row_with_add(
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
                            let mut row =
                                branch_row(model, Branch::Case(id), case.name.clone(), || {
                                    load_case_rows(model, case)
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
        fill_reference_branches(&mut groups, visible, model, state);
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
            Branch::Reference(object) => Message::SelectObject(*object),
            _ => Message::ToggleBranch(id.clone()),
        },
        Message::ToggleBranch,
        Message::ScrollTo,
    );
    let header = container(
        text("Model Tree")
            .size(typography::SUBTITLE)
            .font(typography::PANEL_HEADER),
    )
    .width(Fill)
    .padding(sizes::SIDEBAR_PADDING)
    .style(|theme| container::Style::default().background(colors::get(theme).tool_hover));
    panel(column![header, container(content).padding(sizes::SIDEBAR_PADDING)])
        .height(Fill)
        .width(Fill)
        .into()
}

/// Build child rows for a single load case.
fn load_case_rows<'a>(model: &ViewModel, case: &LoadCase) -> Vec<Row<'a>> {
    vec![
        detail_row(format!("Type  {}", case.kind)),
        detail_row(format!("Self-weight factor  {}", case.self_weight_factor)),
        group_row(
            model,
            Branch::NodeLoads(case.id),
            "Node loads",
            case.node_loads.len(),
            Vec::new,
        ),
        group_row(
            model,
            Branch::FrameLoads(case.id),
            "Frame loads",
            case.frame_loads.len(),
            Vec::new,
        ),
        group_row(
            model,
            Branch::ShellLoads(case.id),
            "Shell loads",
            case.shell_loads.len(),
            Vec::new,
        ),
    ]
}

/// Build detail rows for a frame section's shape and computed properties.
fn frame_section_rows<'a>(state: &ModelState, section: &FrameSection) -> Vec<Row<'a>> {
    let p = section.geometry.properties();
    vec![
        detail_row(state.frame_section_shape_summary(section)),
        detail_row(format!("Area  {:.5e} m²", p.area)),
        detail_row(format!(
            "Centroid (2, 3)  {:.5e}, {:.5e} m",
            p.centroid[0], p.centroid[1]
        )),
        detail_row(format!("As2  {:.5e} m²", p.shear_area_2)),
        detail_row(format!("As3  {:.5e} m²", p.shear_area_3)),
        detail_row(format!("I22  {:.5e} m⁴", p.i22)),
        detail_row(format!("I33  {:.5e} m⁴", p.i33)),
        detail_row(format!("I23  {:.5e} m⁴", p.i23)),
        detail_row(format!("Principal I max  {:.5e} m⁴", p.principal[0])),
        detail_row(format!("Principal I min  {:.5e} m⁴", p.principal[1])),
        detail_row(format!(
            "Principal angle  {:.5}°",
            p.principal_angle_rad.to_degrees()
        )),
        detail_row(format!("r2  {:.5e} m", p.radii_of_gyration[0])),
        detail_row(format!("r3  {:.5e} m", p.radii_of_gyration[1])),
        detail_row(format!("J  {:.5e} m⁴", p.torsion_constant)),
        detail_row(format!(
            "Mesh  {} nodes · {} elements",
            section.geometry.mesh().vertices.len(),
            section.geometry.mesh().triangles.len()
        )),
    ]
}
