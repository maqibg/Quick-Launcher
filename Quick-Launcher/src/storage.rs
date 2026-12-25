use crate::model::{
    AppEntry, Group, LauncherState, UiSettings, APP_VERSION, INVALID_GROUP_ID,
};
use rusqlite::{params, Connection};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub fn data_dir() -> Result<PathBuf, String> {
    if let Ok(dir) = std::env::var("QUICK_LAUNCHER_DATA_DIR") {
        if !dir.trim().is_empty() {
            return Ok(PathBuf::from(dir));
        }
    }
    if let Ok(base) = std::env::var("LOCALAPPDATA") {
        if !base.trim().is_empty() {
            return Ok(PathBuf::from(base).join("my-quickstart"));
        }
    }
    crate::platform::app_base_dir()
        .map(|p| p.join("data"))
        .ok_or_else(|| "Cannot determine data directory".to_string())
}

pub fn db_path() -> Result<PathBuf, String> {
    if let Ok(path) = std::env::var("QUICK_LAUNCHER_DB") {
        if !path.trim().is_empty() {
            return Ok(PathBuf::from(path));
        }
    }
    Ok(data_dir()?.join("launcher.db"))
}

fn configure_connection(conn: &Connection) -> Result<(), String> {
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "busy_timeout", "5000")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "cache_size", "-4000")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "temp_store", "2")
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn ensure_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        r#"
CREATE TABLE IF NOT EXISTS meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS groups (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  position INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS apps (
  id TEXT PRIMARY KEY,
  group_id TEXT NOT NULL,
  name TEXT NOT NULL,
  path TEXT NOT NULL,
  args TEXT NOT NULL,
  run_as_admin INTEGER NOT NULL DEFAULT 0,
  keywords TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT '',
  content TEXT NOT NULL DEFAULT '',
  icon TEXT NOT NULL DEFAULT '',
  position INTEGER NOT NULL,
  added_at INTEGER NOT NULL,
  FOREIGN KEY(group_id) REFERENCES groups(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_apps_group_position ON apps(group_id, position);
CREATE TABLE IF NOT EXISTS app_icons (
  app_id TEXT PRIMARY KEY,
  icon TEXT NOT NULL,
  updated_at INTEGER NOT NULL
);
"#,
    )
    .map_err(|e| e.to_string())
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> bool {
    let sql = format!("SELECT COUNT(1) FROM pragma_table_info('{table}') WHERE name = ?1");
    conn.query_row(&sql, [column], |row| row.get::<_, i64>(0))
        .unwrap_or(0)
        > 0
}

fn ensure_columns(conn: &Connection) -> Result<(), String> {
    // Keep the schema readable by the previous Tauri build.
    let _ = conn.execute(
        "INSERT OR IGNORE INTO app_icons (app_id, icon, updated_at)
         SELECT id, icon, added_at FROM apps WHERE icon != ''",
        [],
    );
    let required = [
        ("icon", "ALTER TABLE apps ADD COLUMN icon TEXT NOT NULL DEFAULT ''"),
        (
            "run_as_admin",
            "ALTER TABLE apps ADD COLUMN run_as_admin INTEGER NOT NULL DEFAULT 0",
        ),
        (
            "keywords",
            "ALTER TABLE apps ADD COLUMN keywords TEXT NOT NULL DEFAULT ''",
        ),
        ("note", "ALTER TABLE apps ADD COLUMN note TEXT NOT NULL DEFAULT ''"),
        (
            "content",
            "ALTER TABLE apps ADD COLUMN content TEXT NOT NULL DEFAULT ''",
        ),
    ];
    for (column, sql) in required {
        if !column_exists(conn, "apps", column) {
            let _ = conn.execute(sql, []);
        }
    }
    Ok(())
}

fn open_configured() -> Result<Connection, String> {
    let path = db_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(&path).map_err(|e| e.to_string())?;
    configure_connection(&conn)?;
    ensure_schema(&conn)?;
    ensure_columns(&conn)?;
    Ok(conn)
}

fn read_settings(conn: &Connection) -> UiSettings {
    let raw: String = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'ui_settings' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap_or_default();
    if raw.trim().is_empty() {
        return UiSettings::default();
    }
    let mut settings = serde_json::from_str::<UiSettings>(&raw).unwrap_or_default();
    settings.normalize();
    settings
}

pub fn load_state() -> Result<Option<LauncherState>, String> {
    let conn = open_configured()?;
    let group_count: i64 = conn
        .query_row("SELECT COUNT(1) FROM groups", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    if group_count == 0 {
        return Ok(None);
    }
    let saved_active: String = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'active_group_id' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap_or_default();

    let mut group_stmt = conn
        .prepare("SELECT id, name FROM groups ORDER BY position ASC")
        .map_err(|e| e.to_string())?;
    let group_rows = group_stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?;
    let mut groups = Vec::new();
    for row in group_rows {
        let (id, name) = row.map_err(|e| e.to_string())?;
        groups.push(Group {
            id,
            name,
            apps: Vec::new(),
        });
    }

    let mut app_stmt = conn
        .prepare(
            "SELECT id, group_id, name, path, args, run_as_admin, keywords, note, content, added_at
             FROM apps ORDER BY group_id ASC, position ASC",
        )
        .map_err(|e| e.to_string())?;
    let app_rows = app_stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, i64>(9)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut apps_by_group: HashMap<String, Vec<AppEntry>> = HashMap::new();
    for row in app_rows {
        let (id, group_id, name, path, args, admin, keywords, note, content, added_at) =
            row.map_err(|e| e.to_string())?;
        apps_by_group.entry(group_id).or_default().push(AppEntry {
            id,
            name,
            path,
            args: crate::model::non_empty(args),
            run_as_admin: admin != 0,
            keywords: crate::model::non_empty(keywords),
            note: crate::model::non_empty(note),
            content: crate::model::non_empty(content),
            icon: None,
            added_at,
        });
    }
    for group in &mut groups {
        if let Some(apps) = apps_by_group.remove(&group.id) {
            group.apps = apps;
        }
    }
    let active = if !saved_active.is_empty() && groups.iter().any(|g| g.id == saved_active) {
        saved_active
    } else {
        groups.first().map(|g| g.id.clone()).unwrap_or_default()
    };
    let settings = read_settings(&conn);
    let mut state = LauncherState {
        version: APP_VERSION,
        active_group_id: active,
        groups,
        settings,
    };
    state.normalize();
    Ok(Some(state))
}

pub fn save_state(state: &LauncherState) -> Result<(), String> {
    let mut conn = open_configured()?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let active = if state.active_group_id != INVALID_GROUP_ID
        && state.groups.iter().any(|g| g.id == state.active_group_id)
    {
        state.active_group_id.as_str()
    } else {
        state
            .groups
            .first()
            .map(|g| g.id.as_str())
            .unwrap_or_default()
    };
    tx.execute(
        "INSERT INTO meta(key, value) VALUES('active_group_id', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![active],
    )
    .map_err(|e| e.to_string())?;
    let settings_json = serde_json::to_string(&state.settings).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO meta(key, value) VALUES('ui_settings', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![settings_json],
    )
    .map_err(|e| e.to_string())?;

    let mut group_ids = HashSet::new();
    let mut app_ids = HashSet::new();
    for (group_pos, group) in state.groups.iter().enumerate() {
        group_ids.insert(group.id.clone());
        tx.execute(
            "INSERT INTO groups(id, name, position) VALUES(?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, position = excluded.position",
            params![group.id, group.name, group_pos as i64],
        )
        .map_err(|e| e.to_string())?;
        for (app_pos, app) in group.apps.iter().enumerate() {
            app_ids.insert(app.id.clone());
            tx.execute(
                "INSERT INTO apps(id, group_id, name, path, args, run_as_admin, keywords, note, content, icon, position, added_at)
                 VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT(id) DO UPDATE SET
                   group_id = excluded.group_id,
                   name = excluded.name,
                   path = excluded.path,
                   args = excluded.args,
                   run_as_admin = excluded.run_as_admin,
                   keywords = excluded.keywords,
                   note = excluded.note,
                   content = excluded.content,
                   icon = excluded.icon,
                   position = excluded.position,
                   added_at = excluded.added_at",
                params![
                    app.id,
                    group.id,
                    app.name,
                    app.path,
                    app.args.as_deref().unwrap_or(""),
                    app.run_as_admin,
                    app.keywords.as_deref().unwrap_or(""),
                    app.note.as_deref().unwrap_or(""),
                    app.content.as_deref().unwrap_or(""),
                    "",
                    app_pos as i64,
                    app.added_at
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    let existing_app_ids: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT id FROM apps")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row.map_err(|e| e.to_string())?);
        }
        ids
    };
    for id in existing_app_ids {
        if !app_ids.contains(&id) {
            tx.execute("DELETE FROM apps WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            tx.execute("DELETE FROM app_icons WHERE app_id = ?1", params![id])
                .map_err(|e| e.to_string())?;
        }
    }
    let existing_group_ids: Vec<String> = {
        let mut stmt = tx
            .prepare("SELECT id FROM groups")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(row.map_err(|e| e.to_string())?);
        }
        ids
    };
    for id in existing_group_ids {
        if !group_ids.contains(&id) {
            tx.execute("DELETE FROM groups WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())
}
