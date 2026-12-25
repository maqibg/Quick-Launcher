    use super::*;
    use cpui::Key;
    use cpui_test::{Harness, Role, Setup};
    use cpui_desktop::Acquired;
    use std::time::Duration;

    fn save_snapshot(harness: &Harness<LauncherApp>, path: &std::path::Path) {
        let snap = harness.snapshot();
        let mut rgba = Vec::with_capacity(snap.pixels.len() * 4);
        for &pixel in &snap.pixels {
            let a = (pixel >> 24) & 0xff;
            let r = (pixel >> 16) & 0xff;
            let g = (pixel >> 8) & 0xff;
            let b = pixel & 0xff;
            rgba.extend_from_slice(&[r as u8, g as u8, b as u8, a as u8]);
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        image::save_buffer(path, &rgba, snap.width, snap.height, image::ColorType::Rgba8)
            .expect("save snapshot");
    }

    fn sidebar_group_point(app: &LauncherApp, index: usize) -> (f32, f32) {
        // The sidebar starts below the 44 px topbar: 10 px padding + half a 34 px row.
        // Rows advance by their height plus the 6 px gap.
        let x = app.state.settings.sidebar_width as f32 * 0.5;
        let y = 44.0 + 10.0 + 17.0 + index as f32 * 40.0;
        (x, y)
    }

    fn settings_tab_point(win_w: f32, index: usize) -> (f32, f32) {
        let panel_x = win_w - 420.0 - 14.0;
        let inner_w = 420.0 - 28.0;
        let tab_w = (inner_w - 4.0 - 18.0) / 4.0;
        let x = panel_x + 14.0 + 2.0 + tab_w * 0.5 + index as f32 * (tab_w + 6.0);
        let y = 58.0 + 14.0 + 9.0 + 10.0 + 2.0 + 16.0;
        (x, y)
    }

    fn click_group(harness: &mut Harness<LauncherApp>, index: usize) {
        harness.click_at(sidebar_group_point(&harness.app, index));
        harness.settle();
    }

    #[test]
    #[ignore]
    fn snapshot_probe() {
        let source_db = std::env::var("QL_TEST_DB").expect("QL_TEST_DB");
        let snapshot_dir =
            PathBuf::from(std::env::var("QL_SNAPSHOT_DIR").expect("QL_SNAPSHOT_DIR"));
        let work_dir = std::env::temp_dir().join(format!(
            "ql-cpui-harness-{}-{}",
            std::process::id(),
            crate::model::now_ms()
        ));
        std::fs::create_dir_all(&work_dir).expect("work dir");
        let db_path = work_dir.join("launcher.db");
        std::fs::copy(&source_db, &db_path).expect("copy fixture db");
        std::env::set_var("QUICK_LAUNCHER_DB", &db_path);
        std::env::set_var("QUICK_LAUNCHER_DATA_DIR", &work_dir);

        let instance = match SingleInstance::acquire(&format!(
            "com.cat.quick-launcher.cpui.harness.{}",
            std::process::id()
        )) {
            Ok(Acquired::Held(instance)) => instance,
            other => panic!("instance: {:?}", other.map(|_| ())),
        };
        let app = LauncherApp::new(instance);
        let fonts = build_fonts(&app.state.settings);
        let (_, _, colors) = build_themes(&app.state.settings);
        let setup = Setup::new()
            .size(800, 600)
            .theme(if colors.is_dark {
                cpui::Theme::dark()
            } else {
                cpui::Theme::light()
            })
            .fonts(fonts)
            .motion(false);
        let mut harness = Harness::with(setup, app);
        harness.app.init_workers(Waker::new(|| {}));
        for _ in 0..80 {
            std::thread::sleep(Duration::from_millis(45));
            harness.advance(Duration::from_millis(220));
            if harness.app.bg_ready.is_some() {
                break;
            }
        }
        harness.advance(Duration::from_millis(250));
        std::thread::sleep(Duration::from_millis(200));
        harness.advance(Duration::from_millis(80));
        save_snapshot(&harness, &snapshot_dir.join("01-main.png"));

        // Pressing the empty top bar only moves the window after the pointer leaves the
        // original 4 px dead zone.
        harness.press_at((150.0, 22.0));
        let nudged = harness.move_to((152.0, 22.0));
        assert!(!nudged.drag_window, "a 2 px wobble keeps the window still");
        let dragging_window = harness.move_to((180.0, 42.0));
        assert!(dragging_window.drag_window, "dragging the top bar moves the window");
        harness.release_at((180.0, 42.0));
        harness.settle();

        // Walk every group with the legacy data so all icon and title rows get exercised.
        let groups_snapshot = harness.app.state.groups.clone();
        let initial_group_index = groups_snapshot
            .iter()
            .position(|g| g.id == harness.app.state.active_group_id)
            .expect("initial active group");
        for (index, group) in groups_snapshot.iter().enumerate() {
            click_group(&mut harness, index);
            assert_eq!(harness.app.state.active_group_id, group.id);
            for _ in 0..18 {
                std::thread::sleep(Duration::from_millis(55));
                harness.advance(Duration::from_millis(120));
            }
            save_snapshot(
                &harness,
                &snapshot_dir.join(format!("groups-{index:02}.png")),
            );
        }
        click_group(&mut harness, initial_group_index);

        let lang = harness.app.lang;
        // Footer buttons and settings tabs are custom-drawn controls, so drive them by
        // position the way a pointer does.
        harness.click_at((43.0, 573.0));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("02-settings-appearance.png"));

        harness.click_at(settings_tab_point(800.0, 1));
        harness.advance(Duration::from_millis(80));
        save_snapshot(&harness, &snapshot_dir.join("03-settings-layout.png"));

        harness.click_at(settings_tab_point(800.0, 2));
        harness.advance(Duration::from_millis(80));
        save_snapshot(&harness, &snapshot_dir.join("04-settings-behavior.png"));

        harness.click_at(settings_tab_point(800.0, 3));
        harness.advance(Duration::from_millis(80));
        save_snapshot(&harness, &snapshot_dir.join("05-settings-hotkey.png"));

        // The floating panel follows a drag that starts on its title, and stays inside the
        // window like the original one did.
        // The frame that handles the move must already show the panel at its new position,
        // not one move behind like a release-time catch-up would be.
        harness.press_at((500.0, 84.0));
        harness.move_to((300.0, 204.0));
        assert_eq!(harness.app.settings_panel_pos, Some((166.0, 178.0)));
        save_snapshot(&harness, &snapshot_dir.join("05a-settings-dragging.png"));
        harness.release_at((300.0, 204.0));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("05b-settings-dragged.png"));
        harness.drag_at((300.0, 205.0), (4.0, 599.0));
        harness.settle();
        assert_eq!(harness.app.settings_panel_pos, Some((8.0, 324.0)));
        harness.key(Key::Escape);
        harness.settle();

        // Light theme rendering with the same custom background.
        harness.app.state.settings.theme = "light".into();
        harness.app.bg_ready = None;
        harness.app.bg_last_requested = None;
        harness.app.bg_desired = None;
        for _ in 0..160 {
            std::thread::sleep(Duration::from_millis(35));
            harness.advance(Duration::from_millis(160));
            if harness.app.bg_ready.is_some() {
                break;
            }
        }
        harness.advance(Duration::from_millis(120));
        save_snapshot(&harness, &snapshot_dir.join("06-light-theme.png"));
        harness.app.state.settings.theme = "dark".into();
        harness.app.bg_ready = None;
        harness.app.bg_last_requested = None;
        harness.app.bg_desired = None;
        for _ in 0..160 {
            std::thread::sleep(Duration::from_millis(35));
            harness.advance(Duration::from_millis(160));
            if harness.app.bg_ready.is_some() {
                break;
            }
        }
        harness.advance(Duration::from_millis(120));

        // Card context menu and editor.
        harness.secondary_click_at((250.0, 108.0));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("07-app-menu.png"));
        harness.click(Role::MenuItem, t(lang, "menu.edit"));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("08-app-editor.png"));
        harness.click(Role::Button, t(lang, "common.cancel"));
        harness.settle();

        // The full real group fills the viewport, so use its sparsest populated group for
        // blank-area interactions. Small fixture databases may already have a blank area.
        let group_index = harness
            .app
            .state
            .groups
            .iter()
            .position(|g| !g.apps.is_empty())
            .expect("populated group");
        let sparse_index = harness
            .app
            .state
            .groups
            .iter()
            .enumerate()
            .filter(|(_, g)| !g.apps.is_empty())
            .min_by_key(|(_, g)| g.apps.len())
            .map(|(i, _)| i)
            .unwrap_or(group_index);
        if sparse_index != harness
            .app
            .state
            .groups
            .iter()
            .position(|g| g.id == harness.app.state.active_group_id)
            .unwrap_or(usize::MAX)
        {
            click_group(&mut harness, sparse_index);
        }
        let sparse_id = harness.app.state.groups[sparse_index].id.clone();

        // Blank-area menu and built-in picker.
        harness.secondary_click_at((700.0, 575.0));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("09-blank-menu.png"));
        harness.click(Role::MenuItem, t(lang, "menu.addBuiltin"));
        harness.settle();
        for _ in 0..10 {
            std::thread::sleep(Duration::from_millis(25));
            harness.advance(Duration::from_millis(90));
        }
        save_snapshot(&harness, &snapshot_dir.join("10-builtin-picker.png"));
        harness.click(Role::Button, t(lang, "common.close"));
        harness.settle();

        // New URL form.
        harness.secondary_click_at((700.0, 575.0));
        harness.settle();
        harness.click(Role::MenuItem, t(lang, "menu.addUrl"));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("11-new-url.png"));

        // Fill the URL form, save, and check the new entry on the active group.
        harness.click_at((400.0, 174.0));
        harness.type_text("Example");
        harness.click_at((400.0, 242.0));
        for _ in 0..8 {
            harness.key(Key::Backspace);
        }
        harness.type_text("https://example.com");
        harness.advance(Duration::from_millis(80));
        save_snapshot(&harness, &snapshot_dir.join("12-new-url-filled.png"));
        harness.click(Role::Button, t(lang, "common.save"));
        harness.settle();
        assert!(harness.app.dialog.is_none(), "URL dialog closes after save");
        let target_group = harness.app.current_target_group_id();
        let group = harness
            .app
            .state
            .groups
            .iter()
            .find(|g| g.id == target_group)
            .expect("active group");
        assert_eq!(group.apps[0].path, "url:https://example.com");
        assert_eq!(group.apps[0].name, "Example");
        save_snapshot(&harness, &snapshot_dir.join("13-after-url.png"));

        // Search across all groups and clear it with Escape.
        harness.click_at((400.0, 22.0));
        harness.type_text("star");
        harness.settle();
        assert_eq!(harness.app.search, "star");
        assert!(!harness.app.view.items.is_empty());
        assert!(harness
            .app
            .view
            .items
            .iter()
            .all(|item| item.app.searchable_lower().contains("star")));
        save_snapshot(&harness, &snapshot_dir.join("14-search.png"));
        harness.key(Key::Escape);
        harness.settle();
        assert!(harness.app.search.is_empty(), "Escape clears the search");

        // Ctrl-click selects without launching; Escape clears the selection.
        harness.hold_command(true);
        harness.click_at((250.0, 108.0));
        harness.hold_command(false);
        harness.settle();
        assert_eq!(harness.app.selected.len(), 1);
        save_snapshot(&harness, &snapshot_dir.join("15-selected.png"));
        harness.key(Key::Escape);
        harness.settle();
        assert!(harness.app.selected.is_empty(), "Escape clears selection");

        // Drag the first card onto the second and confirm the order changes.
        let active_id = harness.app.state.active_group_id.clone();
        let before_ids: Vec<String> = harness
            .app
            .state
            .groups
            .iter()
            .find(|g| g.id == active_id)
            .expect("active")
            .apps
            .iter()
            .map(|a| a.id.clone())
            .collect();
        // Lift the first card over the empty wallpaper to photograph the ghost by itself;
        // Escape cancels, so the order stays as it was.
        harness.press_at((250.0, 108.0));
        harness.move_to((650.0, 450.0));
        save_snapshot(&harness, &snapshot_dir.join("16a-card-ghost.png"));
        harness.key(Key::Escape);
        harness.release_at((650.0, 450.0));
        harness.settle();
        // Drag the first card onto the second and confirm the order changes.
        harness.press_at((250.0, 108.0));
        harness.move_to((455.0, 108.0));
        harness.advance(Duration::from_millis(16));
        save_snapshot(&harness, &snapshot_dir.join("16a-card-dragging.png"));
        harness.release_at((455.0, 108.0));
        harness.settle();
        let after_ids: Vec<String> = harness
            .app
            .state
            .groups
            .iter()
            .find(|g| g.id == active_id)
            .expect("active")
            .apps
            .iter()
            .map(|a| a.id.clone())
            .collect();
        assert_ne!(before_ids, after_ids, "dragging reorders the cards");
        save_snapshot(&harness, &snapshot_dir.join("16-reordered.png"));

        // Validate all paths; if anything is missing, the invalid group becomes active.
        harness.click_at((110.0, 573.0));
        harness.settle();
        if !harness.app.invalid_ids.is_empty() {
            assert_eq!(harness.app.state.active_group_id, INVALID_GROUP_ID);
            save_snapshot(&harness, &snapshot_dir.join("17-invalid-view.png"));
            click_group(&mut harness, sparse_index);
            assert_eq!(harness.app.state.active_group_id, active_id);
            assert_eq!(active_id, sparse_id);
        }

        // UWP picker loads the Start menu app list off the UI thread.
        harness.secondary_click_at((700.0, 575.0));
        harness.settle();
        harness.click(Role::MenuItem, t(lang, "menu.addUwpApp"));
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("18-uwp-loading.png"));
        for _ in 0..160 {
            harness.advance(Duration::from_millis(80));
            if !harness.app.uwp_loading && harness.app.uwp_cache.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(45));
        }
        assert!(harness.app.uwp_cache.is_some(), "UWP list loaded");
        harness.settle();
        save_snapshot(&harness, &snapshot_dir.join("19-uwp-picker.png"));
        harness.click(Role::Button, t(lang, "common.close"));
        harness.settle();
        std::fs::remove_dir_all(&work_dir).ok();
    }
