use super::*;
use crate::i18n::t;
use crate::model::{new_id, INVALID_GROUP_ID};
use crate::platform;
use cpui::Ui;
use std::collections::HashSet;

impl LauncherApp {
    pub(crate) fn find_app(&self, app_id: &str) -> Option<&crate::model::AppEntry> {
        self.state
            .app_location(app_id)
            .map(|(gi, ai)| &self.state.groups[gi].apps[ai])
    }

    pub(super) fn launch_app(&mut self, app_id: &str, admin: Option<bool>, _ui: &mut Ui<'_>) {
        let Some(entry) = self.find_app(app_id).cloned() else {
            return;
        };
        match platform::launch_entry(&entry, admin) {
            Ok(()) => {}
            Err(err) if err == "error.adminRunUnsupported" => {
                self.toast_error(t(self.lang, "error.adminRunUnsupported").to_string());
            }
            Err(err) => {
                self.toast_error(format!("{}: {err}", t(self.lang, "toast.openFailed")));
            }
        }
    }

    pub(super) fn remove_app(&mut self, app_id: &str) {
        let Some((gi, ai)) = self.state.app_location(app_id) else {
            return;
        };
        self.state.groups[gi].apps.remove(ai);
        self.selected.remove(app_id);
        self.invalid_ids.remove(app_id);
        self.ensure_active_group();
        self.structure_changed();
    }

    pub(super) fn move_app_to_group(&mut self, app_id: &str, target_group: &str) {
        if !self.state.groups.iter().any(|g| g.id == target_group) {
            return;
        }
        let Some((gi, ai)) = self.state.app_location(app_id) else {
            return;
        };
        if self.state.groups[gi].id == target_group {
            return;
        }
        let app = self.state.groups[gi].apps.remove(ai);
        if let Some(target) = self.state.groups.iter_mut().find(|g| g.id == target_group) {
            target.apps.push(app);
            self.structure_changed();
        }
    }

    pub(super) fn copy_app_to_group(&mut self, app_id: &str, target_group: &str) {
        let Some(source) = self.find_app(app_id).cloned() else {
            return;
        };
        let Some(target_name) = self
            .state
            .groups
            .iter()
            .find(|g| g.id == target_group)
            .map(|g| g.name.clone())
        else {
            return;
        };
        let duplicate = self
            .state
            .groups
            .iter()
            .find(|g| g.id == target_group)
            .is_some_and(|g| g.apps.iter().any(|a| a.path == source.path));
        if duplicate {
            self.toast_info(format!(
                "{}: {target_name}",
                if self.lang.is_zh() {
                    "已存在于分组"
                } else {
                    "Already in group"
                }
            ));
            return;
        }
        let mut copied = source;
        copied.id = new_id();
        copied.added_at = crate::model::now_ms();
        if let Some(target) = self.state.groups.iter_mut().find(|g| g.id == target_group) {
            target.apps.push(copied);
            self.structure_changed();
            self.toast_success(format!(
                "{}: {target_name}",
                if self.lang.is_zh() {
                    "已复制到"
                } else {
                    "Copied to"
                }
            ));
        }
    }

    pub(super) fn remove_selected(&mut self) {
        if self.selected.is_empty() {
            return;
        }
        for group in &mut self.state.groups {
            group.apps.retain(|a| !self.selected.contains(&a.id));
        }
        for id in &self.selected {
            self.invalid_ids.remove(id);
        }
        self.selected.clear();
        self.last_clicked = None;
        self.ensure_active_group();
        self.structure_changed();
    }

    pub(super) fn move_selected_to(&mut self, target_group: &str) {
        if self.selected.is_empty()
            || !self.state.groups.iter().any(|g| g.id == target_group)
        {
            return;
        }
        let mut moving = Vec::new();
        for group in &mut self.state.groups {
            let mut kept = Vec::with_capacity(group.apps.len());
            for app in group.apps.drain(..) {
                if self.selected.contains(&app.id) {
                    moving.push(app);
                } else {
                    kept.push(app);
                }
            }
            group.apps = kept;
        }
        if let Some(target) = self.state.groups.iter_mut().find(|g| g.id == target_group) {
            target.apps.extend(moving);
        }
        self.selected.clear();
        self.last_clicked = None;
        self.structure_changed();
    }

    pub(super) fn add_group(&mut self) {
        let existing: Vec<String> = self.state.groups.iter().map(|g| g.name.clone()).collect();
        let name = platform::unique_group_name(&existing);
        let group = crate::model::Group {
            id: new_id(),
            name,
            apps: Vec::new(),
        };
        let id = group.id.clone();
        self.state.groups.push(group);
        self.state.active_group_id = id.clone();
        self.last_real_group_id = id;
        self.selected.clear();
        self.structure_changed();
    }

    pub(super) fn remove_group(&mut self, group_id: &str) {
        if self.state.groups.len() <= 1 {
            return;
        }
        let Some(index) = self.state.groups.iter().position(|g| g.id == group_id) else {
            return;
        };
        let removed = self.state.groups.remove(index);
        let removed_ids: HashSet<String> = removed.apps.iter().map(|a| a.id.clone()).collect();
        self.selected.retain(|id| !removed_ids.contains(id));
        self.invalid_ids.retain(|id| !removed_ids.contains(id));
        if self.state.active_group_id == group_id {
            self.state.active_group_id = self
                .state
                .groups
                .first()
                .map(|g| g.id.clone())
                .unwrap_or_default();
        }
        if self.last_real_group_id == group_id {
            self.last_real_group_id = self
                .state
                .groups
                .first()
                .map(|g| g.id.clone())
                .unwrap_or_default();
        }
        self.ensure_active_group();
        self.structure_changed();
    }

    pub(super) fn reorder_app(
        &mut self,
        app_id: &str,
        from_group: &str,
        to_group: &str,
        raw_index: usize,
    ) {
        let Some(from_group_obj) = self.state.groups.iter().find(|g| g.id == from_group) else {
            return;
        };
        if !self.state.groups.iter().any(|g| g.id == to_group) {
            return;
        }
        let Some(from_index) = from_group_obj.apps.iter().position(|a| a.id == app_id) else {
            return;
        };
        let target_len = self
            .state
            .groups
            .iter()
            .find(|g| g.id == to_group)
            .map(|g| g.apps.len())
            .unwrap_or(0);
        let mut insert_at = raw_index.min(target_len);
        if from_group == to_group && from_index < insert_at && insert_at != target_len {
            insert_at = insert_at.saturating_sub(1);
        }
        let Some(from_pos) = self.state.groups.iter().position(|g| g.id == from_group) else {
            return;
        };
        let app = self.state.groups[from_pos].apps.remove(from_index);
        let Some(target_pos) = self.state.groups.iter().position(|g| g.id == to_group) else {
            return;
        };
        let insert_at = insert_at.min(self.state.groups[target_pos].apps.len());
        self.state.groups[target_pos].apps.insert(insert_at, app);
        if from_group != to_group {
            if let Some(name) = self
                .state
                .groups
                .iter()
                .find(|g| g.id == to_group)
                .map(|g| g.name.clone())
            {
                self.toast_success(format!(
                    "{}: {name}",
                    if self.lang.is_zh() {
                        "已移动到"
                    } else {
                        "Moved to"
                    }
                ));
            }
        }
        self.ensure_active_group();
        self.structure_changed();
    }

    pub(super) fn reorder_group(&mut self, group_id: &str, raw_index: usize) {
        let total = self.state.groups.len();
        let Some(from_index) = self.state.groups.iter().position(|g| g.id == group_id) else {
            return;
        };
        let mut raw = raw_index.min(total);
        if raw > from_index {
            raw = raw.saturating_sub(1);
        }
        let raw = raw.min(total.saturating_sub(1));
        if raw == from_index {
            return;
        }
        let group = self.state.groups.remove(from_index);
        self.state.groups.insert(raw, group);
        self.structure_changed();
    }

    pub(super) fn validate_all(&mut self) {
        let mut invalid = HashSet::new();
        for group in &self.state.groups {
            for app in &group.apps {
                if !platform::validate_path(&app.path) {
                    invalid.insert(app.id.clone());
                }
            }
        }
        let count = invalid.len();
        self.invalid_ids = invalid;
        self.state_revision = self.state_revision.wrapping_add(1);
        if count > 0 {
            self.state.active_group_id = INVALID_GROUP_ID.into();
            self.toast_info(if self.lang.is_zh() {
                format!("发现 {count} 个失效项")
            } else {
                format!("Found {count} invalid item(s)")
            });
        } else {
            self.ensure_active_group();
            self.toast_success(t(self.lang, "toast.allValid").to_string());
        }
    }
}
