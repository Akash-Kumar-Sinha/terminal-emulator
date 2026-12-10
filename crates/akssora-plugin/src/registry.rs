use std::collections::{HashMap, HashSet};

use crate::plugin::{
    AkssoraPlugin, PluginCommand, PluginContext, PluginKeyAction, PluginManifest, PluginPanel,
    PluginPermission,
};

struct RegisteredPlugin {
    manifest: PluginManifest,
    granted: HashSet<PluginPermission>,
    instance: Box<dyn AkssoraPlugin>,
}

// INFO: Central registry maintaining active plugin instances, enforcing capability boundaries, and managing lifecycles.
#[derive(Default)]
pub struct PluginRegistry {
    plugins: HashMap<String, RegisteredPlugin>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(
        &mut self,
        mut plugin: Box<dyn AkssoraPlugin>,
        recent_commands: Vec<String>,
    ) -> anyhow::Result<()> {
        let manifest = plugin.manifest();
        if manifest.id.trim().is_empty() {
            anyhow::bail!("plugin manifest id cannot be empty");
        }
        if self.plugins.contains_key(&manifest.id) {
            anyhow::bail!("plugin '{}' is already registered", manifest.id);
        }
        let ctx = PluginContext::new(&manifest.permissions, recent_commands);
        plugin.on_load(&ctx)?;
        let granted: HashSet<PluginPermission> = manifest.permissions.iter().copied().collect();
        self.plugins.insert(
            manifest.id.clone(),
            RegisteredPlugin {
                manifest,
                granted,
                instance: plugin,
            },
        );
        Ok(())
    }

    pub fn unregister(&mut self, id: &str) -> anyhow::Result<bool> {
        if let Some(mut entry) = self.plugins.remove(id) {
            entry.instance.on_unload()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn count(&self) -> usize {
        self.plugins.len()
    }

    pub fn manifests(&self) -> Vec<&PluginManifest> {
        self.plugins.values().map(|e| &e.manifest).collect()
    }

    pub fn execute_command(
        &mut self,
        plugin_id: &str,
        command_id: &str,
        recent_commands: Vec<String>,
    ) -> anyhow::Result<String> {
        let entry = self
            .plugins
            .get_mut(plugin_id)
            .ok_or_else(|| anyhow::anyhow!("plugin '{plugin_id}' not found"))?;
        if !entry.granted.contains(&PluginPermission::RegisterCommand) {
            anyhow::bail!("plugin '{plugin_id}' lacks RegisterCommand permission");
        }
        let ctx = PluginContext::new(&entry.manifest.permissions, recent_commands);
        entry.instance.execute_command(command_id, &ctx)
    }

    pub fn collect_commands(&self) -> Vec<(String, PluginCommand)> {
        let mut out = Vec::new();
        for (id, entry) in &self.plugins {
            if entry.granted.contains(&PluginPermission::RegisterCommand) {
                for cmd in entry.instance.commands() {
                    out.push((id.clone(), cmd));
                }
            }
        }
        out
    }

    pub fn collect_panels(&self) -> Vec<(String, PluginPanel)> {
        let mut out = Vec::new();
        for (id, entry) in &self.plugins {
            if entry.granted.contains(&PluginPermission::ProvidePanel) {
                for panel in entry.instance.panels() {
                    out.push((id.clone(), panel));
                }
            }
        }
        out
    }

    pub fn collect_keybindings(&self) -> Vec<(String, PluginKeyAction)> {
        let mut out = Vec::new();
        for (id, entry) in &self.plugins {
            if entry
                .granted
                .contains(&PluginPermission::RegisterKeybinding)
            {
                for kb in entry.instance.keybindings() {
                    out.push((id.clone(), kb));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestPlugin {
        perms: Vec<PluginPermission>,
        unloaded: bool,
    }

    impl AkssoraPlugin for TestPlugin {
        fn manifest(&self) -> PluginManifest {
            PluginManifest {
                id: "test.plugin".to_string(),
                name: "Test Plugin".to_string(),
                version: "0.1.0".to_string(),
                description: "Unit test plugin".to_string(),
                author: "Akssora".to_string(),
                permissions: self.perms.clone(),
            }
        }

        fn on_unload(&mut self) -> anyhow::Result<()> {
            self.unloaded = true;
            Ok(())
        }

        fn commands(&self) -> Vec<PluginCommand> {
            vec![PluginCommand {
                id: "hello".to_string(),
                title: "Say Hello".to_string(),
                description: "Test command".to_string(),
            }]
        }

        fn execute_command(
            &mut self,
            command_id: &str,
            ctx: &PluginContext,
        ) -> anyhow::Result<String> {
            let count = ctx.recent_commands()?.len();
            Ok(format!("{command_id}:{count}"))
        }
    }

    #[test]
    fn test_plugin_lifecycle_and_permission_enforcement() {
        let mut registry = PluginRegistry::new();
        let plugin = Box::new(TestPlugin {
            perms: vec![PluginPermission::RegisterCommand],
            unloaded: false,
        });
        registry
            .register(plugin, vec!["secret_cmd".to_string()])
            .expect("register plugin");
        assert_eq!(registry.count(), 1);
        assert_eq!(registry.collect_commands().len(), 1);
        assert_eq!(registry.collect_panels().len(), 0);

        // Executing command tries to read history without ReadCommandHistory permission -> denied
        let err = registry
            .execute_command("test.plugin", "hello", vec!["ls".to_string()])
            .unwrap_err();
        assert!(err.to_string().contains("ReadCommandHistory"));

        assert!(registry.unregister("test.plugin").expect("unregister"));
        assert_eq!(registry.count(), 0);
    }

    #[test]
    fn test_plugin_with_granted_history_permission_succeeds() {
        let mut registry = PluginRegistry::new();
        let plugin = Box::new(TestPlugin {
            perms: vec![
                PluginPermission::RegisterCommand,
                PluginPermission::ReadCommandHistory,
            ],
            unloaded: false,
        });
        registry.register(plugin, vec![]).expect("register");
        let res = registry
            .execute_command("test.plugin", "hello", vec!["git status".to_string()])
            .expect("should execute");
        assert_eq!(res, "hello:1");
    }
}
