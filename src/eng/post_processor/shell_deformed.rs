use crate::eng::fem_solver::api::Error;
use crate::models::{
    NodeId,
    output::deformed::{DeformedCorner, DeformedShell, DeformedShellCorners},
    geometry::ShellNodes,
};
use super::SolvedCase;

pub(super) fn deformed_shells(result: &SolvedCase<'_>) -> Result<Vec<DeformedShell>, Error> {
    let mut shells = Vec::with_capacity(result.model.shells.len());
    let corner = |id: NodeId| -> Result<DeformedCorner, Error> {
        let node = result.model.nodes.get(id).ok_or(Error::InvalidNode(id))?;
        let idx = result.model.nodes.dense_index(id).ok_or(Error::InvalidNode(id))?;
        let displacement = *result.displacements.get(idx).ok_or(Error::InvalidNode(id))?;
        if node.position.iter().any(|v| !v.is_finite())
            || displacement.iter().any(|v| !v.is_finite())
        {
            return Err(Error::NonFiniteResult);
        }
        Ok(DeformedCorner {
            position: node.position,
            displacement,
        })
    };

    for (_, shell) in result.model.shells.iter() {
        let corners = match shell.nodes {
            ShellNodes::Triangle([a, b, c]) => {
                DeformedShellCorners::Triangle([corner(a)?, corner(b)?, corner(c)?])
            }
            ShellNodes::Quad([a, b, c, d]) => {
                DeformedShellCorners::Quad([corner(a)?, corner(b)?, corner(c)?, corner(d)?])
            }
        };
        let slice: &[DeformedCorner] = match &corners {
            DeformedShellCorners::Triangle(c) => c,
            DeformedShellCorners::Quad(c) => c,
        };
        let mut max_edge_m = 0.0_f64;
        let mut peak_displacement_m = 0.0_f64;
        for i in 0..slice.len() {
            let a = slice[i];
            let b = slice[(i + 1) % slice.len()];
            let edge = (b.position[0] - a.position[0])
                .hypot(b.position[1] - a.position[1])
                .hypot(b.position[2] - a.position[2]);
            let disp = a.displacement[0]
                .hypot(a.displacement[1])
                .hypot(a.displacement[2]);
            max_edge_m = max_edge_m.max(edge);
            peak_displacement_m = peak_displacement_m.max(disp);
        }
        if !max_edge_m.is_finite() || !peak_displacement_m.is_finite() {
            return Err(Error::NonFiniteResult);
        }
        shells.push(DeformedShell {
            corners,
            max_edge_m,
            peak_displacement_m,
        });
    }
    Ok(shells)
}
