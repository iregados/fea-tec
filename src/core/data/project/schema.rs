use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(super) struct ProjectJson {
    pub(super) nodes: Vec<NodeJson>,
    pub(super) frames: Vec<FrameJson>,
    pub(super) shells: Vec<ShellJson>,
    pub(super) shell_sections: Vec<ShellSectionJson>,
    pub(super) materials: Vec<MaterialJson>,
    pub(super) frame_sections: Vec<FrameSectionJson>,
    pub(super) restraints: BTreeMap<u64, RestraintJson>,
    pub(super) frame_properties: BTreeMap<u64, FramePropertyJson>,
    pub(super) shell_properties: BTreeMap<u64, ShellPropertyJson>,
    pub(super) load_cases: Vec<LoadCaseJson>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct NodeJson {
    pub(super) id: u64,
    pub(super) label: String,
    pub(super) position: [f64; 3],
    pub(super) local_angles_deg: [f64; 3],
}

#[derive(Serialize, Deserialize)]
pub(super) struct FrameJson {
    pub(super) id: u64,
    pub(super) label: String,
    pub(super) nodes: [u64; 2],
    pub(super) roll_deg: f64,
}

#[derive(Serialize, Deserialize)]
pub(super) struct ShellJson {
    pub(super) id: u64,
    pub(super) angle_deg: f64,
    pub(super) label: String,
    pub(super) nodes: Vec<u64>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct ShellSectionJson {
    pub(super) id: u64,
    pub(super) name: String,
    pub(super) thickness_m: f64,
}

#[derive(Serialize, Deserialize)]
pub(super) struct MaterialJson {
    pub(super) id: u64,
    pub(super) name: String,
    pub(super) young_mpa: f64,
    pub(super) shear_mpa: f64,
    pub(super) poisson: f64,
    pub(super) gamma_kn_m3: f64,
}

#[derive(Serialize, Deserialize)]
pub(super) struct FrameSectionJson {
    pub(super) id: u64,
    pub(super) name: String,
    pub(super) shape: FrameSectionShapeJson,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
pub(super) enum FrameSectionShapeJson {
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
pub(super) struct RestraintJson {
    pub(super) u1: bool,
    pub(super) u2: bool,
    pub(super) u3: bool,
    pub(super) r1: bool,
    pub(super) r2: bool,
    pub(super) r3: bool,
}

#[derive(Serialize, Deserialize)]
pub(super) struct FramePropertyJson {
    pub(super) material: Option<u64>,
    pub(super) section: Option<u64>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct ShellPropertyJson {
    pub(super) material: Option<u64>,
    pub(super) section: Option<u64>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct LoadCaseJson {
    pub(super) id: u64,
    pub(super) name: String,
    pub(super) kind: LoadCaseKindJson,
    pub(super) self_weight_factor: f64,
    pub(super) node_loads: BTreeMap<u64, NodeLoadJson>,
    pub(super) frame_loads: BTreeMap<u64, FrameLoadJson>,
    pub(super) shell_loads: BTreeMap<u64, ShellLoadJson>,
}

#[derive(Serialize, Deserialize)]
pub(super) enum LoadCaseKindJson {
    Dead,
    Custom,
}

#[derive(Serialize, Deserialize)]
pub(super) enum CoordSystemJson {
    Global,
    Local,
}

#[derive(Serialize, Deserialize)]
pub(super) struct NodeLoadJson {
    pub(super) coord: CoordSystemJson,
    pub(super) force: [f64; 3],
    pub(super) moment: [f64; 3],
}

#[derive(Serialize, Deserialize)]
pub(super) struct FrameLoadJson {
    pub(super) coord: CoordSystemJson,
    pub(super) uniform: [f64; 3],
}

#[derive(Serialize, Deserialize)]
pub(super) struct ShellLoadJson {
    pub(super) coord: CoordSystemJson,
    pub(super) uniform: [f64; 3],
}
