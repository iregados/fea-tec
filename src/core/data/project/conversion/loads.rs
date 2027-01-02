use std::collections::HashSet;

use crate::core::domain::{file::validate, load};

use super::super::schema::{CoordSystemJson, LoadCaseJson, LoadCaseKindJson};
use crate::models::{
    FrameId, NodeId, ShellId,
    geometry::{Frame, Node, Shell},
    load::{FrameLoad, LoadCase, LoadCaseId, LoadCaseKind, LoadCoordSystem, NodeLoad, ShellLoad},
    utils::EntityStore,
};

pub(super) fn load_cases(
    raw: Vec<LoadCaseJson>,
    nodes: &EntityStore<NodeId, Node>,
    frames: &EntityStore<FrameId, Frame>,
    shells: &EntityStore<ShellId, Shell>,
) -> Result<EntityStore<LoadCaseId, LoadCase>, String> {
    let mut case_names = HashSet::with_capacity(raw.len());
    let cases = raw.into_iter().map(|c| {
        if !validate::validate_name(&mut case_names, &c.name) {
            return Err(format!("Invalid or duplicate load case '{}'.", c.name));
        }
        c.into_case(nodes, frames, shells)
    }).collect::<Result<Vec<_>, String>>()?;

    validate::validate_dead(&cases)?;
    EntityStore::try_from_entries(cases.into_iter().map(|c| (c.id, c)))
}

fn from_coord(coord: CoordSystemJson) -> LoadCoordSystem {
    match coord {
        CoordSystemJson::Global => LoadCoordSystem::Global,
        CoordSystemJson::Local => LoadCoordSystem::Local,
    }
}

impl LoadCaseJson {
    fn into_case(
        self,
        nodes: &EntityStore<NodeId, Node>,
        frames: &EntityStore<FrameId, Frame>,
        shells: &EntityStore<ShellId, Shell>,
    ) -> Result<LoadCase, String> {
        let name = self.name.trim();
        validate::self_weight(name, self.self_weight_factor)?;
        let mut node_loads = EntityStore::new();
        for (id, l) in self.node_loads {
            let id = NodeId(id);
            let load = NodeLoad {
                coord: from_coord(l.coord),
                force: l.force,
                moment: l.moment,
            };
            validate::node_load(name, id, &load, nodes)?;
            if let Some(load) = load::node::normalize(load) {
                node_loads.set(id, Some(load));
            }
        }
        let mut frame_loads = EntityStore::new();
        for (id, l) in self.frame_loads {
            let id = FrameId(id);
            let load = FrameLoad {
                coord: from_coord(l.coord),
                uniform: l.uniform,
            };
            validate::frame_load(name, id, &load, frames)?;
            if let Some(load) = load::frame::normalize(load) {
                frame_loads.set(id, Some(load));
            }
        }
        let mut shell_loads = EntityStore::new();
        for (id, l) in self.shell_loads {
            let id = ShellId(id);
            let load = ShellLoad {
                coord: from_coord(l.coord),
                uniform: l.uniform,
            };
            validate::shell_load(name, id, &load, shells)?;
            if let Some(load) = load::shell::normalize(load) {
                shell_loads.set(id, Some(load));
            }
        }
        let kind = match self.kind {
            LoadCaseKindJson::Dead => LoadCaseKind::Dead,
            LoadCaseKindJson::Custom => LoadCaseKind::Custom,
        };
        Ok(LoadCase::new(
            LoadCaseId(self.id), name.to_owned(), kind, self.self_weight_factor, node_loads, frame_loads,
            shell_loads,
        ))
    }
}
