use std::collections::HashSet;
use std::sync::Arc;

use crate::core::data::project::{FrameSectionJson, FrameSectionShapeJson, MaterialJson, ShellSectionJson};
use crate::models::{
    frame_section::{EvaluatedFrameSection, FrameSection, FrameSectionId, FrameSectionShape},
    material::{Material, MaterialId},
    shell_section::{ShellSection, ShellSectionId, ShellSectionLibrary},
};

pub(super) fn materials(raw: Vec<MaterialJson>) -> Result<(Vec<Material>, HashSet<u64>), String> {
    let mut material_ids = HashSet::new();
    let mut material_names = HashSet::new();
    let materials = raw.into_iter().map(|m| {
        if m.id == 0 || !material_ids.insert(m.id) {
            return Err(format!("Invalid or duplicate material id '{}'.", m.id));
        }
        let name = m.name.trim();
        if name.is_empty() || !material_names.insert(name.to_ascii_lowercase()) {
            return Err(format!("Invalid or duplicate material name '{}'.", m.name));
        }
        if !m.young_mpa.is_finite() || m.young_mpa <= 0.0
            || !m.shear_mpa.is_finite() || m.shear_mpa <= 0.0
            || !m.poisson.is_finite() || m.poisson <= -1.0 || m.poisson >= 0.5
            || !m.gamma_kn_m3.is_finite() || m.gamma_kn_m3 < 0.0
        {
            return Err(format!("Material '{}' has invalid properties.", m.name));
        }
        Ok(Material {
            id: MaterialId(m.id),
            name: m.name,
            young_mpa: m.young_mpa,
            shear_mpa: m.shear_mpa,
            poisson: m.poisson,
            gamma_kn_m3: m.gamma_kn_m3,
        })
    }).collect::<Result<Vec<_>, String>>()?;
    Ok((materials, material_ids))
}

pub(super) fn shell_sections(raw: Vec<ShellSectionJson>) -> Result<(ShellSectionLibrary, HashSet<u64>), String> {
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    let mut shell_sections = Vec::with_capacity(raw.len());
    for item in raw {
        let section = Arc::new(ShellSection::new(
            ShellSectionId(item.id), &item.name, item.thickness_m,
        )?);
        if !ids.insert(item.id)
            || !names.insert(section.name.to_ascii_lowercase())
        {
            return Err(format!("Duplicate shell section ID or name '{}'.", item.name));
        }
        shell_sections.push(section);
    }
    Ok((shell_sections, ids))
}

pub(super) fn frame_sections(raw: Vec<FrameSectionJson>) -> Result<(Vec<FrameSection>, HashSet<u64>), String> {
    let mut section_ids = HashSet::new();
    let mut section_names = HashSet::new();
    let sections = raw
        .into_iter()
        .map(|s| {
            if s.id == 0 || !section_ids.insert(s.id) {
                return Err(format!("Invalid or duplicate section id '{}'.", s.id));
            }
            let name = s.name.trim().to_owned();
            if name.is_empty() || !section_names.insert(name.to_ascii_lowercase()) {
                return Err(format!("Invalid or duplicate section name '{}'.", s.name));
            }
            let shape = match s.shape {
                FrameSectionShapeJson::Rectangular { width_m, height_m } => FrameSectionShape::Rectangular { width_m, height_m },
                FrameSectionShapeJson::Circular { diameter_m } => FrameSectionShape::Circular { diameter_m },
                FrameSectionShapeJson::TSection {
                    flange_width_m,
                    height_m,
                    flange_thickness_m,
                    web_thickness_m,
                } => FrameSectionShape::TSection {
                    flange_width_m,
                    height_m,
                    flange_thickness_m,
                    web_thickness_m,
                },
                FrameSectionShapeJson::ISection {
                    top_flange_width_m,
                    bottom_flange_width_m,
                    height_m,
                    top_flange_thickness_m,
                    bottom_flange_thickness_m,
                    web_thickness_m,
                } => FrameSectionShape::ISection {
                    top_flange_width_m,
                    bottom_flange_width_m,
                    height_m,
                    top_flange_thickness_m,
                    bottom_flange_thickness_m,
                    web_thickness_m,
                },
                FrameSectionShapeJson::HollowCircular {
                    outer_diameter_m,
                    wall_thickness_m,
                } => FrameSectionShape::HollowCircular {
                    outer_diameter_m,
                    wall_thickness_m,
                },
                FrameSectionShapeJson::HollowRectangular {
                    width_m,
                    height_m,
                    flange_thickness_m,
                    web_thickness_m,
                } => FrameSectionShape::HollowRectangular {
                    width_m,
                    height_m,
                    flange_thickness_m,
                    web_thickness_m,
                },
            };
            let geometry = EvaluatedFrameSection::evaluate(shape)
                .map_err(|error| format!("Cannot evaluate section '{name}'. {error}"))?;
            Ok(FrameSection { id: FrameSectionId(s.id), name, geometry })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((sections, section_ids))
}
