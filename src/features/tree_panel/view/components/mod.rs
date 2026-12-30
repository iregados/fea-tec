mod geometry;
mod references;

use std::collections::BTreeMap;
use std::sync::Arc;

use futures_signals::signal::ReadOnlyMutable;
use iced::widget::{column, container, text};
use iced::{Element, Fill};

use super::super::domain::{format_frame_load, format_nodal_load, format_shell_load};
use super::view_model::{Branch, ViewModel};
use crate::core::DefinitionAction;
use crate::core::components::{TreeNode, panel, tree, tree_action};
use crate::core::theme::{colors, sizes, typography};
use crate::models::frame_property::FrameProperty;
use crate::models::geometry::{Frame, Geometry, Node, Shell};
use crate::models::shell_property::ShellProperty;
use crate::models::load::{LoadCase, LoadState};
use crate::models::material::Material;
use crate::models::restraint::RestraintMap;
use crate::models::frame_section::{FrameSection, FrameSectionShape};
use crate::models::selection::{Object, SelectionModel};

pub(crate) struct ModelInput {
    pub(crate) window_height: f32,
    pub(crate) selection: SelectionModel,
    pub(crate) restraints: ReadOnlyMutable<Arc<RestraintMap>>,
    pub(crate) frame_properties: ReadOnlyMutable<BTreeMap<usize, FrameProperty>>,
    pub(crate) shell_properties: ReadOnlyMutable<BTreeMap<usize, ShellProperty>>,
    pub(crate) loads: ReadOnlyMutable<LoadState>,
    pub(crate) materials: ReadOnlyMutable<Vec<Material>>,
    pub(crate) frame_sections: ReadOnlyMutable<Vec<FrameSection>>,
    pub(crate) shell_sections: ReadOnlyMutable<crate::models::shell_section::ShellSectionLibrary>,
}

type Row<'a> = TreeNode<'a, Branch>;

struct Objects<'a> {
    nodes: &'a [Node],
    frames: &'a [Frame],
    shells: &'a [Shell],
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
    on_add: impl Fn() + 'a,
    build: impl FnOnce() -> Vec<Row<'a>>,
) -> Row<'a> {
    let mut row = group(model, id, name, count, build);
    row.trailing = Some(tree_action("+", on_add));
    row
}

pub(crate) fn view<'a>(
    model: &'a ViewModel,
    geometry: &Geometry,
    data: &ModelInput,
    select: impl Fn(Object) + 'a,
    on_define: impl Fn(DefinitionAction) + Copy + 'a,
) -> Element<'a, ()> {
    let groups = {
        let nodes = geometry.nodes.lock_ref();
        let frames = geometry.frames.lock_ref();
        let shells = geometry.shells.lock_ref();
        let objects = Objects { nodes: &nodes, frames: &frames, shells: &shells };
        let restraints = data.restraints.lock_ref();
        let page = (data.window_height / sizes::TREE_ROW_HEIGHT).ceil() as usize;
        let first = model.first_row();
        let buffer = page / 2;
        let visible = first.saturating_sub(buffer)..first + page + buffer;
        let [node_group, frame_group, shell_group] =
            geometry::groups(model, data, &objects, &restraints, &visible);
        let materials = data.materials.lock_ref();
        let sections = data.frame_sections.lock_ref();
        let shell_sections = data.shell_sections.lock_ref();
        let loads = data.loads.lock_ref();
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
                move || on_define(DefinitionAction::AddMaterial),
                || {
                    materials
                        .iter()
                        .map(|m| {
                            let id = m.id;
                            let mut row = branch(model, Branch::Material(id), m.name.clone(), || {
                                vec![
                                    detail(format!("E  {} MPa", m.young_mpa)),
                                    detail(format!("ν  {}", m.poisson)),
                                    detail(format!("G  {:.6} MPa", m.shear_mpa)),
                                    detail(format!("γ  {} kN/m³", m.gamma_kn_m3)),
                                ]
                            });
                            row.trailing = Some(tree_action("✎", move || {
                                on_define(DefinitionAction::EditMaterial(id));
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
                move || on_define(DefinitionAction::AddFrameSection),
                || {
                    sections
                        .iter()
                        .map(|s| {
                            let id = s.id;
                            let mut row =
                                branch(model, Branch::FrameSection(id), s.name.clone(), || frame_section(s));
                            row.trailing = Some(tree_action("✎", move || {
                                on_define(DefinitionAction::EditFrameSection(id));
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
                move || on_define(DefinitionAction::AddShellSection),
                || shell_sections.iter().map(|s| {
                    let id = s.id;
                    let mut row = branch(model, Branch::ShellSection(id), s.name.clone(), || {
                        vec![detail(format!("Thickness  {} m", s.thickness_m()))]
                    });
                    row.trailing = Some(tree_action("✎", move || {
                        on_define(DefinitionAction::EditShellSection(id));
                    }));
                    row
                }).collect(),
            ),
            group_with_add(
                model,
                Branch::Cases,
                "Load cases",
                loads.cases.len(),
                move || on_define(DefinitionAction::AddLoad),
                || {
                    loads
                        .cases
                        .iter()
                        .map(|case| {
                            let id = case.id;
                            let mut row = branch(model, Branch::Case(id), case.name.clone(), || {
                                case_rows(model, case)
                            });
                            row.trailing = Some(tree_action("✎", move || {
                                on_define(DefinitionAction::EditLoad(id));
                            }));
                            row
                        })
                        .collect()
                },
            ),
        ];
        references::fill(&mut groups, visible, model, &objects, &restraints, &loads);
        groups
    };
    let nodes = data.selection.nodes.lock_ref();
    let frames = data.selection.frames.lock_ref();
    let shells = data.selection.shells.lock_ref();
    let content = tree(
        groups,
        |id| match id {
            Branch::Geometry(Object::Node(i)) => nodes.binary_search(i).is_ok(),
            Branch::Geometry(Object::Frame(i)) => frames.binary_search(i).is_ok(),
            Branch::Geometry(Object::Shell(i)) => shells.binary_search(i).is_ok(),
            _ => false,
        },
        move |id| {
            if let Branch::Geometry(object) | Branch::Reference(object) = id {
                select(*object);
            }
        },
        |branch| model.toggle_branch(branch),
        |row| model.scroll_to(row),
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
    let nodal = Branch::NodalLoads(case.id);
    let frame = Branch::FrameLoads(case.id);
    let shell = Branch::ShellLoads(case.id);
    vec![
        detail(format!("Type  {}", case.kind)),
        detail(format!("Self-weight factor  {}", case.self_weight_factor)),
        group(model, nodal, "Nodal loads", case.nodal_loads.len(), Vec::new),
        group(model, frame, "Frame loads", case.frame_loads.len(), Vec::new),
        group(model, shell, "Shell loads", case.shell_loads.len(), Vec::new),
    ]
}

fn frame_section<'a>(s: &FrameSection) -> Vec<Row<'a>> {
    let shape = match s.geometry.shape() {
        FrameSectionShape::Rectangular { width_m, height_m } => {
            format!("Rectangle  {width_m} × {height_m} m")
        }
        FrameSectionShape::Circular { diameter_m } => format!("Circle  Ø {diameter_m} m"),
        FrameSectionShape::TSection {
            flange_width_m,
            height_m,
            flange_thickness_m,
            web_thickness_m,
        } => {
            format!("T  {flange_width_m} × {height_m} m (tf {flange_thickness_m}, tw {web_thickness_m})")
        }
        FrameSectionShape::ISection {
            top_flange_width_m,
            bottom_flange_width_m,
            height_m,
            top_flange_thickness_m,
            bottom_flange_thickness_m,
            web_thickness_m,
        } => {
            format!("I  {top_flange_width_m}/{bottom_flange_width_m} × {height_m} m (tf {top_flange_thickness_m}/{bottom_flange_thickness_m}, tw {web_thickness_m})")
        }
        FrameSectionShape::HollowCircular {
            outer_diameter_m,
            wall_thickness_m,
        } => format!("Hollow circle  Ø {outer_diameter_m} × {wall_thickness_m} m"),
        FrameSectionShape::HollowRectangular {
            width_m,
            height_m,
            flange_thickness_m,
            web_thickness_m,
        } => format!(
            "Hollow rectangle  {width_m} × {height_m} m (tf {flange_thickness_m}, tw {web_thickness_m})"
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
