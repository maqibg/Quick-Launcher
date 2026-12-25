use crate::model::{AppEntry, LauncherState, INVALID_GROUP_ID};
use crate::ui_home::ViewCache;
use std::collections::HashSet;

fn entry(id: &str, name: &str, keywords: &str) -> AppEntry {
    AppEntry {
        id: id.into(),
        name: name.into(),
        keywords: (!keywords.is_empty()).then(|| keywords.into()),
        ..AppEntry::default()
    }
}

#[test]
fn view_cache_lists_active_group_and_searches_every_group() {
    let mut state = LauncherState::default();
    state.groups[0]
        .apps
        .push(entry("first", "Starward", "launcher"));
    state.groups[1]
        .apps
        .push(entry("second", "Editor", "Star Tools"));
    let empty = HashSet::new();
    let mut view = ViewCache::default();

    view.ensure(&state, "", 1, &empty);
    let ids: Vec<&str> = view.items.iter().map(|i| i.app.id.as_str()).collect();
    assert_eq!(ids, ["first"]);

    view.ensure(&state, "  star ", 1, &empty);
    let ids: Vec<&str> = view.items.iter().map(|i| i.app.id.as_str()).collect();
    assert_eq!(ids, ["first", "second"]);
    assert_eq!(view.items[1].group_id, state.groups[1].id);
}

#[test]
fn invalid_view_rebuilds_when_membership_changes_at_same_count() {
    let mut state = LauncherState::default();
    state.groups[0]
        .apps
        .extend([entry("a", "Alpha", ""), entry("b", "Beta", "")]);
    state.active_group_id = INVALID_GROUP_ID.into();
    let mut invalid: HashSet<String> = ["a".to_string()].into();
    let mut view = ViewCache::default();

    view.ensure(&state, "", 1, &invalid);
    let ids: Vec<&str> = view.items.iter().map(|i| i.app.id.as_str()).collect();
    assert_eq!(ids, ["a"]);

    invalid.clear();
    invalid.insert("b".into());
    view.ensure(&state, "", 2, &invalid);
    let ids: Vec<&str> = view.items.iter().map(|i| i.app.id.as_str()).collect();
    assert_eq!(ids, ["b"]);

    let empty = HashSet::new();
    view.ensure(&state, "", 3, &empty);
    assert!(view.items.is_empty());
}
