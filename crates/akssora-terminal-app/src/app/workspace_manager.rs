use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::session_persist::PersistedState;

// INFO: Named project workspace capturing root directory, environment overrides, and persisted tab/pane layout.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceProfile {
    pub name: String,
    pub root_dir: PathBuf,
    pub env_vars: HashMap<String, String>,
    pub layout: PersistedState,
}

impl WorkspaceProfile {
    pub fn workspaces_dir() -> PathBuf {
        let base = if let Ok(dir) = std::env::var("AKSSORA_CONFIG_DIR") {
            PathBuf::from(dir)
        } else if let Ok(home) = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
            PathBuf::from(home).join(".config").join("akssora")
        } else {
            PathBuf::from(".config").join("akssora")
        };
        base.join("workspaces")
    }

    fn sanitize_name(name: &str) -> String {
        name.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    }

    pub fn path_for(dir: &Path, name: &str) -> PathBuf {
        dir.join(format!("{}.ws", Self::sanitize_name(name)))
    }

    pub fn save_to_dir(&self, dir: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(dir)?;
        let path = Self::path_for(dir, &self.name);
        let layout_path = dir.join(format!("{}.session.json", Self::sanitize_name(&self.name)));
        self.layout.save_to_file(&layout_path)?;

        let mut lines = Vec::new();
        lines.push(format!("name={}", self.name.replace('\n', " ")));
        lines.push(format!("root={}", self.root_dir.display()));
        for (k, v) in &self.env_vars {
            let safe_k = k.replace(['=', '\n', '\r'], "_");
            let safe_v = v.replace(['\n', '\r'], " ");
            lines.push(format!("env={safe_k}={safe_v}"));
        }
        let tmp = path.with_extension("ws.tmp");
        std::fs::write(&tmp, lines.join("\n"))?;
        std::fs::rename(&tmp, &path)?;
        Ok(path)
    }

    pub fn load_from_dir(dir: &Path, name: &str) -> Option<Self> {
        let path = Self::path_for(dir, name);
        let content = std::fs::read_to_string(&path).ok()?;
        let mut parsed_name = name.to_string();
        let mut root_dir = PathBuf::from(".");
        let mut env_vars = HashMap::new();

        for line in content.lines() {
            if let Some(val) = line.strip_prefix("name=") {
                parsed_name = val.trim().to_string();
            } else if let Some(val) = line.strip_prefix("root=") {
                root_dir = PathBuf::from(val.trim());
            } else if let Some(kv) = line.strip_prefix("env=")
                && let Some((k, v)) = kv.split_once('=')
            {
                env_vars.insert(k.to_string(), v.to_string());
            }
        }

        let layout_path = dir.join(format!("{}.session.json", Self::sanitize_name(name)));
        let layout = PersistedState::load_from_file(&layout_path).unwrap_or(PersistedState {
            panes: Vec::new(),
            active_tab_id: None,
        });

        Some(Self {
            name: parsed_name,
            root_dir,
            env_vars,
            layout,
        })
    }

    pub fn list_in_dir(dir: &Path) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str()) == Some("ws")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
            {
                names.push(stem.to_string());
            }
        }
        names.sort();
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::session_persist::PersistedPane;

    #[test]
    fn test_named_workspace_save_list_and_restore() {
        let dir = std::env::temp_dir().join(format!("akssora_ws_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        let mut env = HashMap::new();
        env.insert("RUST_LOG".to_string(), "info".to_string());

        let ws = WorkspaceProfile {
            name: "backend-api".to_string(),
            root_dir: PathBuf::from("/tmp"),
            env_vars: env,
            layout: PersistedState {
                panes: vec![PersistedPane {
                    pane_id: 1,
                    tab_id: 1,
                    name: "server".to_string(),
                    custom_name: true,
                    cwd: PathBuf::from("/tmp"),
                }],
                active_tab_id: Some(1),
            },
        };
        ws.save_to_dir(&dir).expect("save workspace");

        let listed = WorkspaceProfile::list_in_dir(&dir);
        assert_eq!(listed, vec!["backend-api".to_string()]);

        let loaded = WorkspaceProfile::load_from_dir(&dir, "backend-api").expect("load workspace");
        assert_eq!(loaded.name, "backend-api");
        assert_eq!(
            loaded.env_vars.get("RUST_LOG").map(String::as_str),
            Some("info")
        );
        assert_eq!(loaded.layout.panes.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
