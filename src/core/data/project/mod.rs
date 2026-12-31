use crate::core::domain::geometry::shell::corner_ids;
use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

mod validation;

use crate::models::{ProjectSnapshot, load::{LoadCaseKind, LoadCoordSystem}, definitions::frame_section::FrameSectionShape};

#[derive(Serialize, Deserialize)]
struct ProjectJson {
    nodes: Vec<NodeJson>,
    frames: Vec<FrameJson>,
    shells: Vec<ShellJson>,
    shell_sections: Vec<ShellSectionJson>,
    materials: Vec<MaterialJson>,
    frame_sections: Vec<FrameSectionJson>,
    restraints: BTreeMap<u64, RestraintJson>,
    frame_properties: BTreeMap<u64, FramePropertyJson>,
    shell_properties: BTreeMap<u64, ShellPropertyJson>,
    load_cases: Vec<LoadCaseJson>,
}

#[derive(Serialize, Deserialize)]
struct NodeJson {
    id: u64,
    label: String,
    position: [f64; 3],
    local_angles_deg: [f64; 3],
}

#[derive(Serialize, Deserialize)]
struct FrameJson {
    id: u64,
    label: String,
    nodes: [u64; 2],
    roll_deg: f64,
}

#[derive(Serialize, Deserialize)]
struct ShellJson {
    id: u64,
    angle_deg: f64,
    label: String,
    nodes: Vec<u64>,
}

#[derive(Serialize, Deserialize)]
struct ShellSectionJson {
    id: u64,
    name: String,
    thickness_m: f64,
}

#[derive(Serialize, Deserialize)]
struct MaterialJson {
    id: u64,
    name: String,
    young_mpa: f64,
    shear_mpa: f64,
    poisson: f64,
    gamma_kn_m3: f64,
}

#[derive(Serialize, Deserialize)]
struct FrameSectionJson {
    id: u64,
    name: String,
    shape: FrameSectionShapeJson,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
enum FrameSectionShapeJson {
    Rectangular { width_m: f64, height_m: f64 },
    Circular { diameter_m: f64 },
    TSection {
        flange_width_m: f64,
        height_m: f64,
        flange_thickness_m: f64,
        web_thickness_m: f64,
    },
    ISection {
        top_flange_width_m: f64,
        bottom_flange_width_m: f64,
        height_m: f64,
        top_flange_thickness_m: f64,
        bottom_flange_thickness_m: f64,
        web_thickness_m: f64,
    },
    HollowCircular {
        outer_diameter_m: f64,
        wall_thickness_m: f64,
    },
    HollowRectangular {
        width_m: f64,
        height_m: f64,
        flange_thickness_m: f64,
        web_thickness_m: f64,
    },
}

#[derive(Serialize, Deserialize)]
struct RestraintJson {
    u1: bool,
    u2: bool,
    u3: bool,
    r1: bool,
    r2: bool,
    r3: bool,
}

#[derive(Serialize, Deserialize)]
struct FramePropertyJson {
    material: Option<u64>,
    section: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct ShellPropertyJson {
    material: Option<u64>,
    section: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct LoadCaseJson {
    id: u64,
    name: String,
    kind: LoadCaseKindJson,
    self_weight_factor: f64,
    node_loads: BTreeMap<u64, NodeLoadJson>,
    frame_loads: BTreeMap<u64, FrameLoadJson>,
    shell_loads: BTreeMap<u64, ShellLoadJson>,
}

#[derive(Serialize, Deserialize)]
enum LoadCaseKindJson {
    Dead,
    Custom,
}

#[derive(Serialize, Deserialize)]
enum CoordSystemJson {
    Global,
    Local,
}

#[derive(Serialize, Deserialize)]
struct NodeLoadJson {
    coord: CoordSystemJson,
    force: [f64; 3],
    moment: [f64; 3],
}

#[derive(Serialize, Deserialize)]
struct FrameLoadJson {
    coord: CoordSystemJson,
    uniform: [f64; 3],
}

#[derive(Serialize, Deserialize)]
struct ShellLoadJson {
    coord: CoordSystemJson,
    uniform: [f64; 3],
}

pub(crate) fn write_json(path: &Path, snapshot: &ProjectSnapshot) -> Result<(), String> {
    let json = to_json(snapshot);
    let text = serde_json::to_string_pretty(&json).map_err(|e| format!("Failed to serialize model: {e}"))?;
    std::fs::write(path, text).map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

pub(crate) fn encode_model(snapshot: &ProjectSnapshot) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&to_json(snapshot)).map_err(|e| format!("Cannot compare model. {e}"))
}

pub(crate) fn read_json(path: &Path) -> Result<ProjectSnapshot, String> {
    validation::build_snapshot(read_definition(path)?)
}

pub(crate) fn read_verified_json(path: &Path, expected: &[u8]) -> Result<ProjectSnapshot, String> {
    let raw = read_definition(path)?;
    let encoded = serde_json::to_vec(&raw).map_err(|e| format!("Cannot compare model. {e}"))?;
    if encoded != expected {
        return Err("Could not verify the saved model. The file differs from the analysis snapshot.".into());
    }
    validation::build_snapshot(raw)
}

/// Compare persisted inputs without rebuilding meshes or local axes.
pub(crate) fn saved_model(path: &Path) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&read_definition(path)?).map_err(|e| format!("Cannot compare model. {e}"))
}

fn read_definition(path: &Path) -> Result<ProjectJson, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("Invalid model JSON: {e}"))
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

fn from_coord(coord: CoordSystemJson) -> LoadCoordSystem {
    match coord {
        CoordSystemJson::Global => LoadCoordSystem::Global,
        CoordSystemJson::Local => LoadCoordSystem::Local,
    }
}
