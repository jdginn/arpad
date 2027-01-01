use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug)]
struct PluginInfo {
    name: String,
    index: Option<i32>,
}

/// Known FX instances for one track. Indices can be temporarily unknown during a reorder.
#[derive(Debug, Default)]
pub(crate) struct PluginCatalog {
    by_guid: HashMap<Uuid, PluginInfo>,
    guid_by_index: HashMap<i32, Uuid>,
}

impl PluginCatalog {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn update_plugin_state(
        &mut self,
        guid: Uuid,
        name: &str,
        index: i32,
    ) -> Result<(), i32> {
        self.update(guid, Some(name), index)
    }

    pub(crate) fn update_plugin_index(&mut self, guid: Uuid, index: i32) -> Result<(), i32> {
        self.update(guid, None, index)
    }

    fn update(&mut self, guid: Uuid, name: Option<&str>, index: i32) -> Result<(), i32> {
        if index < 0 {
            return Err(index);
        }

        let old_index = self.by_guid.get(&guid).and_then(|info| info.index);
        let occupied_by_other = self
            .guid_by_index
            .get(&index)
            .is_some_and(|existing| *existing != guid);
        // A move can shift positions in its range; an insertion can shift the tail.
        let invalidated = if let Some(old) = old_index.filter(|old| *old != index) {
            Some((old.min(index), Some(old.max(index))))
        } else if occupied_by_other {
            Some((index, None))
        } else {
            None
        };
        if let Some((start, end)) = invalidated {
            self.guid_by_index.retain(|position, guid| {
                if *position >= start && end.is_none_or(|end| *position <= end) {
                    self.by_guid.get_mut(guid).unwrap().index = None;
                    false
                } else {
                    true
                }
            });
        } else if let Some(old_index) = old_index {
            self.guid_by_index.remove(&old_index);
        }
        self.guid_by_index.insert(index, guid);
        self.by_guid
            .entry(guid)
            .and_modify(|info| {
                if let Some(name) = name {
                    info.name = name.to_owned();
                }
                info.index = Some(index);
            })
            .or_insert_with(|| PluginInfo {
                name: name.unwrap_or_default().to_owned(),
                index: Some(index),
            });
        Ok(())
    }

    pub(crate) fn delete_by_guid(&mut self, guid: Uuid) {
        let Some(info) = self.by_guid.remove(&guid) else {
            return;
        };
        let Some(removed_index) = info.index else {
            return;
        };
        self.guid_by_index.remove(&removed_index);
        if self.by_guid.values().any(|info| info.index.is_none()) {
            self.guid_by_index.retain(|index, guid| {
                if *index > removed_index {
                    self.by_guid.get_mut(guid).unwrap().index = None;
                    false
                } else {
                    true
                }
            });
            return;
        }
        let shifted: Vec<_> = self
            .guid_by_index
            .iter()
            .filter_map(|(&index, &guid)| (index > removed_index).then_some((index, guid)))
            .collect();
        for (index, _) in &shifted {
            self.guid_by_index.remove(index);
        }
        for (index, guid) in shifted {
            self.guid_by_index.insert(index - 1, guid);
            self.by_guid.get_mut(&guid).unwrap().index = Some(index - 1);
        }
    }

    pub(crate) fn get_fx_guid_from_index(&self, index: i32) -> Option<Uuid> {
        self.guid_by_index.get(&index).copied()
    }

    pub(crate) fn get_name(&self, guid: Uuid) -> Option<&str> {
        self.by_guid
            .get(&guid)
            .map(|info| info.name.as_str())
            .filter(|name| !name.is_empty())
    }

    pub(crate) fn get_index_from_fx_guid(&self, guid: Uuid) -> Option<i32> {
        self.by_guid.get(&guid).and_then(|info| info.index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_and_swap_use_reported_indices_without_guessing() {
        let mut catalog = PluginCatalog::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        catalog.update_plugin_state(a, "A", 0).unwrap();
        catalog.update_plugin_state(b, "B", 1).unwrap();
        catalog.update_plugin_state(c, "C", 2).unwrap();
        catalog.update_plugin_state(a, "A", 2).unwrap();
        assert_eq!(catalog.get_index_from_fx_guid(c), None);
        assert_eq!(catalog.get_index_from_fx_guid(b), None);
        assert_eq!(catalog.get_fx_guid_from_index(0), None);
        assert_eq!(catalog.get_fx_guid_from_index(2), Some(a));
        catalog.update_plugin_state(c, "C", 0).unwrap();
        catalog.update_plugin_state(b, "B", 1).unwrap();
        assert_eq!(catalog.get_index_from_fx_guid(a), Some(2));
        assert_eq!(catalog.get_index_from_fx_guid(b), Some(1));
        assert_eq!(catalog.get_index_from_fx_guid(c), Some(0));
        catalog.update_plugin_state(c, "C", 0).unwrap();
        assert_eq!(catalog.get_fx_guid_from_index(0), Some(c));
    }

    #[test]
    fn insert_collision_and_delete_keep_both_maps_consistent() {
        let mut catalog = PluginCatalog::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        catalog.update_plugin_state(a, "A", 0).unwrap();
        catalog.update_plugin_state(b, "B", 1).unwrap();
        catalog.update_plugin_state(c, "C", 0).unwrap();
        assert_eq!(catalog.get_index_from_fx_guid(a), None);
        catalog.update_plugin_state(a, "A", 2).unwrap();
        catalog.update_plugin_state(b, "B", 1).unwrap();
        catalog.delete_by_guid(c);
        assert_eq!(catalog.get_fx_guid_from_index(0), Some(b));
        assert_eq!(catalog.get_fx_guid_from_index(1), Some(a));
        assert_eq!(catalog.get_index_from_fx_guid(b), Some(0));
        assert_eq!(catalog.get_index_from_fx_guid(a), Some(1));
        assert_eq!(catalog.get_index_from_fx_guid(c), None);
    }

    #[test]
    fn invalid_indices_do_not_change_catalog() {
        let mut catalog = PluginCatalog::new();
        let a = Uuid::new_v4();
        catalog.update_plugin_state(a, "A", 0).unwrap();
        assert_eq!(catalog.update_plugin_state(a, "A", -1), Err(-1));
        assert_eq!(catalog.get_index_from_fx_guid(a), Some(0));
        assert_eq!(catalog.get_fx_guid_from_index(0), Some(a));
    }

    #[test]
    fn deletion_of_displaced_instance_preserves_reported_indices() {
        let mut catalog = PluginCatalog::new();
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        catalog.update_plugin_state(a, "A", 0).unwrap();
        catalog.update_plugin_state(b, "B", 1).unwrap();
        catalog.update_plugin_state(a, "A", 1).unwrap();
        catalog.delete_by_guid(b);
        assert_eq!(catalog.get_index_from_fx_guid(a), Some(1));
        assert_eq!(catalog.get_fx_guid_from_index(1), Some(a));
        catalog.update_plugin_state(a, "A", 0).unwrap();
        assert_eq!(catalog.get_index_from_fx_guid(a), Some(0));
    }

    #[test]
    fn repeated_chain_reports_reconcile_move_from_end_to_start() {
        let mut catalog = PluginCatalog::new();
        let dc = Uuid::new_v4();
        let mjuc = Uuid::new_v4();
        let nova = Uuid::new_v4();
        for chain in [
            vec![(dc, "DC1A3")],
            vec![(dc, "DC1A3"), (mjuc, "MJUCjr")],
            vec![(dc, "DC1A3"), (mjuc, "MJUCjr"), (nova, "Nova")],
            vec![(nova, "Nova"), (dc, "DC1A3"), (mjuc, "MJUCjr")],
        ] {
            for (index, (guid, name)) in chain.into_iter().enumerate() {
                let index = index as i32;
                catalog.update_plugin_index(guid, index).unwrap();
                catalog.update_plugin_state(guid, name, index).unwrap();
                catalog.update_plugin_index(guid, index).unwrap();
            }
        }
        for (index, guid) in [nova, dc, mjuc].into_iter().enumerate() {
            assert_eq!(catalog.get_fx_guid_from_index(index as i32), Some(guid));
            assert_eq!(catalog.get_index_from_fx_guid(guid), Some(index as i32));
        }
    }

    #[test]
    fn deletion_reports_before_delete_preserve_the_new_chain() {
        let mut catalog = PluginCatalog::new();
        let dc = Uuid::new_v4();
        let mjuc = Uuid::new_v4();
        let nova = Uuid::new_v4();
        for (index, guid) in [nova, dc, mjuc].into_iter().enumerate() {
            catalog.update_plugin_index(guid, index as i32).unwrap();
        }
        catalog.update_plugin_index(nova, 0).unwrap();
        catalog.update_plugin_index(mjuc, 1).unwrap();
        catalog.delete_by_guid(dc);
        assert_eq!(catalog.get_index_from_fx_guid(nova), Some(0));
        assert_eq!(catalog.get_index_from_fx_guid(mjuc), Some(1));
        assert_eq!(catalog.get_index_from_fx_guid(dc), None);

        catalog.update_plugin_index(mjuc, 0).unwrap();
        catalog.delete_by_guid(nova);
        assert_eq!(catalog.get_index_from_fx_guid(mjuc), Some(0));
        assert_eq!(catalog.get_fx_guid_from_index(0), Some(mjuc));
        assert_eq!(catalog.get_index_from_fx_guid(nova), None);
    }
}
