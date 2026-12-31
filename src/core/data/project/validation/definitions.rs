use std::collections::HashSet;

use crate::core::domain::definitions::frame_section;
use crate::core::domain::file::validate;

use crate::core::data::project::{FrameSectionJson, FrameSectionShapeJson, MaterialJson, ShellSectionJson};
use crate::models::{
    definitions::frame_section::{FrameSection, FrameSectionId, FrameSectionShape},
    definitions::material::{Material, MaterialId},
    definitions::shell_section::{ShellSection, ShellSectionId, ShellSectionLibrary},
    utils::EntityStore,
};

pub(super) fn materials(raw: Vec<MaterialJson>) -> Result<EntityStore<MaterialId, Material>, String> {
    let mut material_names = HashSet::with_capacity(raw.len());
    let materials = raw.into_iter().map(|m| {
        if !validate::validate_name(&mut material_names, &m.name) {
            return Err(format!("Invalid or duplicate material name '{}'.", m.name));
        }
        let item = Material {
            id: MaterialId(m.id),
            name: m.name,
            young: m.young_mpa,
            shear: m.shear_mpa,
            poisson: m.poisson,
            gamma: m.gamma_kn_m3,
        };
        validate::validate_material(&item)
            .map_err(|error| format!("Material '{}'. {error}", item.name))?;
        Ok(item)
    }).collect::<Result<Vec<_>, String>>()?;
    EntityStore::try_from_entries(materials.into_iter().map(|m| (m.id, m)))
}

pub(super) fn shell_sections(raw: Vec<ShellSectionJson>) -> Result<ShellSectionLibrary, String> {
    let mut names = HashSet::with_capacity(raw.len());
    let mut shell_sections = Vec::with_capacity(raw.len());
    for item in raw {
        let section = ShellSection {
            id: ShellSectionId(item.id),
            name: item.name.trim().to_owned(),
            thickness: item.thickness_m,
        };
        validate::validate_shell_section(&section)?;
        if !validate::validate_name(&mut names, &section.name) {
            return Err(format!("Duplicate shell section name '{}'.", item.name));
        }
        shell_sections.push((section.id, section));
    }
    EntityStore::try_from_entries(shell_sections)
}

pub(super) fn frame_sections(raw: Vec<FrameSectionJson>) -> Result<EntityStore<FrameSectionId, FrameSection>, String> {
    let mut section_names = HashSet::with_capacity(raw.len());
    let sections = raw
        .into_iter()
        .map(|s| {
            let name = s.name.trim().to_owned();
            if !validate::validate_name(&mut section_names, &name) {
                return Err(format!("Invalid or duplicate section name '{}'.", s.name));
            }
            let shape = match s.shape {
                FrameSectionShapeJson::Rectangular { width_m: width, height_m: height } => FrameSectionShape::Rectangular { width, height },
                FrameSectionShapeJson::Circular { diameter_m: diameter } => FrameSectionShape::Circular { diameter },
                FrameSectionShapeJson::TSection {
                    flange_width_m: flange_width,
                    height_m: height,
                    flange_thickness_m: flange_thickness,
                    web_thickness_m: web_thickness,
                } => FrameSectionShape::TSection {
                    flange_width,
                    height,
                    flange_thickness,
                    web_thickness,
                },
                FrameSectionShapeJson::ISection {
                    top_flange_width_m: top_flange_width,
                    bottom_flange_width_m: bottom_flange_width,
                    height_m: height,
                    top_flange_thickness_m: top_flange_thickness,
                    bottom_flange_thickness_m: bottom_flange_thickness,
                    web_thickness_m: web_thickness,
                } => FrameSectionShape::ISection {
                    top_flange_width,
                    bottom_flange_width,
                    height,
                    top_flange_thickness,
                    bottom_flange_thickness,
                    web_thickness,
                },
                FrameSectionShapeJson::HollowCircular {
                    outer_diameter_m: outer_diameter,
                    wall_thickness_m: wall_thickness,
                } => FrameSectionShape::HollowCircular {
                    outer_diameter,
                    wall_thickness,
                },
                FrameSectionShapeJson::HollowRectangular {
                    width_m: width,
                    height_m: height,
                    flange_thickness_m: flange_thickness,
                    web_thickness_m: web_thickness,
                } => FrameSectionShape::HollowRectangular {
                    width,
                    height,
                    flange_thickness,
                    web_thickness,
                },
            };
            validate::validate_frame_section(shape)
                .map_err(|error| format!("Invalid section '{name}'. {error}"))?;
            let geometry = frame_section::evaluate(shape)
                .map_err(|error| format!("Cannot evaluate section '{name}'. {error}"))?;
            Ok(FrameSection { id: FrameSectionId(s.id), name, geometry })
        })
        .collect::<Result<Vec<_>, String>>()?;
    EntityStore::try_from_entries(sections.into_iter().map(|s| (s.id, s)))
}
