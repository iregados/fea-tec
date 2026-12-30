use std::collections::{HashMap, HashSet};

// 1 µm in model metres: absorbs f64 roundoff in translation deltas without merging distinct nodes.
const MERGE_TOL: f64 = 1e-6;
const GRID_LIMIT: f64 = 1e12;

fn key(point: [f64; 3]) -> [u64; 3] {
    point.map(|v| if v == 0.0 { 0 } else { v.to_bits() })
}

pub(in crate::features::transform) fn ordered([a, b]: [usize; 2]) -> [usize; 2] {
    [a.min(b), a.max(b)]
}

pub(in crate::features::transform) struct SpatialIndex {
    cells: HashMap<[i64; 3], Vec<(usize, [f64; 3])>>,
    exact: HashMap<[u64; 3], usize>,
}

impl SpatialIndex {
    pub(in crate::features::transform) fn new() -> Self {
        Self {
            cells: HashMap::new(),
            exact: HashMap::new(),
        }
    }

    fn cell(point: [f64; 3]) -> Option<[i64; 3]> {
        if point.iter().all(|v| v.abs() < GRID_LIMIT) {
            Some(point.map(|v| (v / MERGE_TOL).floor() as i64))
        } else {
            None
        }
    }

    pub(in crate::features::transform) fn insert(&mut self, index: usize, point: [f64; 3]) {
        if let Some(cell) = Self::cell(point) {
            self.cells.entry(cell).or_default().push((index, point));
        } else {
            self.exact.entry(key(point)).or_insert(index);
        }
    }

    pub(in crate::features::transform) fn find(&self, point: [f64; 3]) -> Option<usize> {
        let Some(base) = Self::cell(point) else {
            return self.exact.get(&key(point)).copied();
        };
        let tol_sq = MERGE_TOL * MERGE_TOL;
        let mut best: Option<(f64, usize)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let neighbor = [base[0] + dx, base[1] + dy, base[2] + dz];
                    let Some(entries) = self.cells.get(&neighbor) else { continue };
                    for &(idx, p) in entries {
                        let d2 = (p[0] - point[0]).powi(2)
                            + (p[1] - point[1]).powi(2)
                            + (p[2] - point[2]).powi(2);
                        if d2 <= tol_sq {
                            let better = match best {
                                None => true,
                                Some((best_d2, best_idx)) => d2 < best_d2 || (d2 == best_d2 && idx < best_idx),
                            };
                            if better {
                                best = Some((d2, idx));
                            }
                        }
                    }
                }
            }
        }
        best.map(|(_, idx)| idx)
    }
}

pub(in crate::features::transform) fn labels<'a>(existing: impl ExactSizeIterator<Item = &'a str>) -> impl Iterator<Item = String> + 'a {
    let first = existing.len() + 1;
    let used: HashSet<_> = existing.collect();
    (first..).map(|i| i.to_string()).filter(move |label| !used.contains(label.as_str()))
}
