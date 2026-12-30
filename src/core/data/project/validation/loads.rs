use std::collections::HashSet;

use crate::core::data::project::{LoadCaseJson, LoadCaseKindJson, from_coord};
use crate::models::load::{
    DEAD, DEAD_ID, FrameLoad, LoadCase, LoadCaseId, LoadCaseKind, LoadState, NodalLoad, ShellLoad,
};

pub(super) fn validate(
    raw: Vec<LoadCaseJson>,
    node_count: usize,
    frame_count: usize,
    shell_count: usize,
) -> Result<LoadState, String> {
    let mut case_ids = HashSet::new();
    let mut case_names = HashSet::new();
    let cases = raw.into_iter().map(|c| {
        if c.id == 0 || !case_ids.insert(c.id) {
            return Err(format!("Invalid or duplicate load case id '{}'.", c.id));
        }
        let name = c.name.trim();
        if name.is_empty() || !case_names.insert(name.to_ascii_lowercase()) {
            return Err(format!("Invalid or duplicate load case '{}'.", c.name));
        }
        c.into_case(node_count, frame_count, shell_count)
    }).collect::<Result<Vec<_>, String>>()?;

    if !cases.first().is_some_and(|c| c.id == DEAD_ID && c.name == DEAD && c.kind == LoadCaseKind::Dead) {
        return Err("The first load case must be DEAD with ID 1 and kind Dead.".into());
    }
    Ok(LoadState { cases })
}

impl LoadCaseJson {
    fn into_case(self, node_count: usize, frame_count: usize, shell_count: usize) -> Result<LoadCase, String> {
        let name = self.name.trim();
        if !self.self_weight_factor.is_finite() {
            return Err(format!("Load case '{name}' has a non-finite self-weight factor."));
        }
        for (&i, load) in &self.nodal_loads {
            if i >= node_count {
                return Err(format!("Load case '{name}' references missing node {i}."));
            }
            if !load.force_kn.iter().chain(&load.moment_kn_m).all(|v| v.is_finite()) {
                return Err(format!("Load case '{name}' has a non-finite load on node {i}."));
            }
        }
        for (&i, load) in &self.frame_loads {
            if i >= frame_count {
                return Err(format!("Load case '{name}' references missing frame {i}."));
            }
            if !load.uniform_kn_m.iter().all(|v| v.is_finite()) {
                return Err(format!("Load case '{name}' has a non-finite load on frame {i}."));
            }
        }
        for (&i, load) in &self.shell_loads {
            if i >= shell_count {
                return Err(format!("Load case '{name}' references missing shell {i}."));
            }
            if !load.uniform_kn_m2.iter().all(|v| v.is_finite()) {
                return Err(format!("Load case '{name}' has a non-finite load on shell {i}."));
            }
        }
        let nodal_loads = self.nodal_loads.into_iter().map(|(i, l)| (i, NodalLoad {
            coord: from_coord(l.coord),
            force_kn: l.force_kn,
            moment_kn_m: l.moment_kn_m,
        })).filter(|(_, l)| !l.is_zero()).collect();
        let frame_loads = self.frame_loads.into_iter().map(|(i, l)| (i, FrameLoad {
            coord: from_coord(l.coord),
            uniform_kn_m: l.uniform_kn_m,
        })).filter(|(_, l)| !l.is_zero()).collect();
        let shell_loads = self.shell_loads.into_iter().map(|(i, l)| (i, ShellLoad {
            coord: from_coord(l.coord),
            uniform_kn_m2: l.uniform_kn_m2,
        })).filter(|(_, l)| !l.is_zero()).collect();
        let kind = match self.kind {
            LoadCaseKindJson::Dead => LoadCaseKind::Dead,
            LoadCaseKindJson::Custom => LoadCaseKind::Custom,
        };
        Ok(LoadCase::new(
            LoadCaseId(self.id), name.to_owned(), kind, self.self_weight_factor, nodal_loads, frame_loads,
            shell_loads,
        ))
    }
}
