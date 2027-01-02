use std::path::Path;

use crate::core::domain::geometry::shell::corner_ids;
use crate::models::{
    ProjectSnapshot,
    definitions::frame_section::FrameSectionShape,
    load::{LoadCaseKind, LoadCoordSystem},
};

use super::schema::{
    CoordSystemJson, FrameJson, FrameLoadJson, FramePropertyJson, FrameSectionJson,
    FrameSectionShapeJson, LoadCaseJson, LoadCaseKindJson, MaterialJson, NodeJson, NodeLoadJson,
    ProjectJson, RestraintJson, ShellJson, ShellLoadJson, ShellPropertyJson, ShellSectionJson,
};

pub(crate) fn write_json(path: &Path, snapshot: &ProjectSnapshot) -> Result<(), String> {
    let json = to_json(snapshot);
    let text = serde_json::to_string_pretty(&json).map_err(|e| format!("Failed to serialize model: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

pub(crate) fn encode_model(snapshot: &ProjectSnapshot) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&to_json(snapshot)).map_err(|e| format!("Cannot compare model. {e}"))
}

fn to_json(s: &ProjectSnapshot) -> ProjectJson {
    ProjectJson {
        nodes: s.nodes.iter_sorted().into_iter().map(|(id, n)| NodeJson {
            id: id.0,
            label: n.label.clone(),
            position: n.position,
            local_angles_deg: n.local_angles_deg,
        }).collect(),
        frames: s.frames.iter_sorted().into_iter().map(|(id, f)| FrameJson {
            id: id.0,
            label: f.label.clone(),
            nodes: f.nodes.map(|id| id.0),
            roll_deg: f.roll_deg,
        }).collect(),
        shell_sections: s.shell_sections.iter_sorted().into_iter().map(|(id, section)| ShellSectionJson {
            id: id.0,
            name: section.name.clone(),
            thickness_m: section.thickness,
        }).collect(),
        shells: s.shells.iter_sorted().into_iter().map(|(id, shell)| ShellJson {
            id: id.0,
            angle_deg: shell.angle_deg,
            label: shell.label.clone(),
            nodes: corner_ids(&shell.nodes).iter().map(|id| id.0).collect(),
        }).collect(),
        materials: s.materials.iter_sorted().into_iter().map(|(id, m)| MaterialJson {
            id: id.0,
            name: m.name.clone(),
            young_mpa: m.young,
            shear_mpa: m.shear,
            poisson: m.poisson,
            gamma_kn_m3: m.gamma,
        }).collect(),
        frame_sections: s.frame_sections.iter_sorted().into_iter().map(|(id, sec)| FrameSectionJson {
            id: id.0,
            name: sec.name.clone(),
            shape: match sec.geometry.shape() {
                FrameSectionShape::Rectangular { width, height } => FrameSectionShapeJson::Rectangular { width_m: width, height_m: height },
                FrameSectionShape::Circular { diameter } => FrameSectionShapeJson::Circular { diameter_m: diameter },
                FrameSectionShape::TSection {
                    flange_width,
                    height,
                    flange_thickness,
                    web_thickness,
                } => FrameSectionShapeJson::TSection {
                    flange_width_m: flange_width,
                    height_m: height,
                    flange_thickness_m: flange_thickness,
                    web_thickness_m: web_thickness,
                },
                FrameSectionShape::ISection {
                    top_flange_width,
                    bottom_flange_width,
                    height,
                    top_flange_thickness,
                    bottom_flange_thickness,
                    web_thickness,
                } => FrameSectionShapeJson::ISection {
                    top_flange_width_m: top_flange_width,
                    bottom_flange_width_m: bottom_flange_width,
                    height_m: height,
                    top_flange_thickness_m: top_flange_thickness,
                    bottom_flange_thickness_m: bottom_flange_thickness,
                    web_thickness_m: web_thickness,
                },
                FrameSectionShape::HollowCircular {
                    outer_diameter,
                    wall_thickness,
                } => FrameSectionShapeJson::HollowCircular {
                    outer_diameter_m: outer_diameter,
                    wall_thickness_m: wall_thickness,
                },
                FrameSectionShape::HollowRectangular {
                    width,
                    height,
                    flange_thickness,
                    web_thickness,
                } => FrameSectionShapeJson::HollowRectangular {
                    width_m: width,
                    height_m: height,
                    flange_thickness_m: flange_thickness,
                    web_thickness_m: web_thickness,
                },
            },
        }).collect(),
        restraints: s.restraints.iter().map(|(id, r)| (id.0, RestraintJson {
            u1: r.u1, u2: r.u2, u3: r.u3, r1: r.r1, r2: r.r2, r3: r.r3,
        })).collect(),
        frame_properties: s.frame_properties.iter().map(|(id, p)| (id.0, FramePropertyJson {
            material: p.material.map(|id| id.0),
            section: p.section.map(|id| id.0),
        })).collect(),
        shell_properties: s.shell_properties.iter().map(|(id, p)| (id.0, ShellPropertyJson {
            material: p.material.map(|id| id.0),
            section: p.section.map(|id| id.0),
        })).collect(),
        load_cases: s.loads.iter_sorted().into_iter().map(|(id, c)| LoadCaseJson {
            id: id.0,
            name: c.name.clone(),
            kind: match c.kind {
                LoadCaseKind::Dead => LoadCaseKindJson::Dead,
                LoadCaseKind::Custom => LoadCaseKindJson::Custom,
            },
            self_weight_factor: c.self_weight_factor,
            node_loads: c.node_loads.iter().map(|(id, l)| (id.0, NodeLoadJson {
                coord: to_coord(l.coord),
                force: l.force,
                moment: l.moment,
            })).collect(),
            frame_loads: c.frame_loads.iter().map(|(id, l)| (id.0, FrameLoadJson {
                coord: to_coord(l.coord),
                uniform: l.uniform,
            })).collect(),
            shell_loads: c.shell_loads.iter().map(|(id, l)| (id.0, ShellLoadJson {
                coord: to_coord(l.coord),
                uniform: l.uniform,
            })).collect(),
        }).collect(),
    }
}

fn to_coord(coord: LoadCoordSystem) -> CoordSystemJson {
    match coord {
        LoadCoordSystem::Global => CoordSystemJson::Global,
        LoadCoordSystem::Local => CoordSystemJson::Local,
    }
}
