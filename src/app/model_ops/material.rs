use super::super::App;
use super::super::history::Edit;
use crate::models::material::Material;

impl App {
    pub(crate) fn commit_materials(&self, items: Vec<Material>) {
        let old_materials = self.materials.items().get_cloned();
        if old_materials == items {
            return;
        }
        let old_props = self.frame_properties.items().get_cloned();
        let old_shell_props = self.shell_properties.items().get_cloned();
        let ids: Vec<_> = items.iter().map(|m| m.id).collect();
        let geometry = self.model.geometry();
        let nodes = geometry.nodes.lock_ref();
        let shells = geometry.shells.lock_ref();
        let shell_sections = self.shell_sections.lock_ref();
        for (i, shell) in shells.iter().enumerate() {
            if let Some(prop) = old_shell_props.get(&i)
                && let Some(id) = prop.material
            {
                let old_mat = old_materials.iter().find(|m| m.id == id).map(|m| (m.young_mpa, m.poisson));
                let new_mat = items.iter().find(|m| m.id == id).map(|m| (m.young_mpa, m.poisson));
                if old_mat != new_mat {
                    let mut next = prop.clone();
                    if new_mat.is_none() {
                        next.material = None;
                    }
                    let prop_ref = (!next.is_empty()).then_some(&next);
                    if let Err(error) = shell.validate(prop_ref, &nodes, &items, &shell_sections, &Default::default()) {
                        self.notifications.error(error);
                        return;
                    }
                }
            }
        }
        self.materials.replace(items);
        self.frame_properties.retain_materials(&ids);
        self.shell_properties.retain_materials(&ids);
        self.properties.retain_materials(&ids);
        self.record_edit(Edit::Materials {
            materials: old_materials,
            frame_properties: old_props,
            shell_properties: old_shell_props,
        });
    }
}
