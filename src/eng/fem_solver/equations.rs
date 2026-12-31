use super::{Error, ProjectSnapshot};

pub(super) struct Equations {
    /// None denotes a zero prescribed displacement or rotation.
    pub free: Vec<Option<u32>>,
    pub count: usize,
}

pub(super) fn number(model: &ProjectSnapshot) -> Result<Equations, Error> {
    let n = model.nodes.len();
    if n == 0 {
        return Err(Error::EmptyProblem);
    }
    if n > i32::MAX as usize / 6 {
        return Err(Error::TooLarge);
    }
    let mut free = vec![Some(0); 6 * n];
    for (node, restraint) in model.restraints.iter() {
        let idx = model.nodes.dense_index(node).ok_or(Error::InvalidNode(node))?;
        for i in 0..6 {
            if restraint.get(i) {
                free[6 * idx + i] = None;
            }
        }
    }
    let mut count = 0;
    for index in free.iter_mut().flatten() {
        *index = count as u32;
        count += 1;
    }
    Ok(Equations { free, count })
}
