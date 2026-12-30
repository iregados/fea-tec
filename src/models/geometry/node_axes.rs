use super::{Axes, GLOBAL_AXES, Node, parse_angle};

pub(crate) fn node_local_axes(angles_deg: [f64; 3]) -> Axes {
    if angles_deg == [0.0; 3] {
        return GLOBAL_AXES;
    }
    // Orient the local basis by rotations about global X, Y and Z, in order.
    let (sx, cx) = angles_deg[0].to_radians().sin_cos();
    let (sy, cy) = angles_deg[1].to_radians().sin_cos();
    let (sz, cz) = angles_deg[2].to_radians().sin_cos();
    let axis1 = [cz * cy, sz * cy, -sy];
    let axis2 = [cz * sy * sx - sz * cx, sz * sy * sx + cz * cx, cy * sx];
    let axis3 = [cz * sy * cx + sz * sx, sz * sy * cx - cz * sx, cy * cx];
    [axis1, axis2, axis3]
}

pub(crate) fn common_node_angles(ids: &[usize], nodes: &[Node]) -> [Option<f64>; 3] {
    let Some((&first_id, rest)) = ids.split_first() else {
        return [Some(0.0); 3];
    };
    let first = nodes.get(first_id).map_or([0.0; 3], |n| n.local_angles_deg);
    let mut angles = [None; 3];
    for (i, slot) in angles.iter_mut().enumerate() {
        let v = first[i];
        if rest.iter().all(|&id| nodes.get(id).map_or(0.0, |n| n.local_angles_deg[i]) == v) {
            *slot = Some(v);
        }
    }
    angles
}

pub(crate) fn parse_node_axes_patch(edits: &[Option<String>; 3]) -> Result<[Option<f64>; 3], &'static str> {
    let mut values = [None; 3];
    for (slot, edit) in values.iter_mut().zip(edits) {
        if let Some(text) = edit {
            *slot = Some(parse_angle(text)?);
        }
    }
    Ok(values)
}
