use std::collections::HashSet;

// INFO: Explicit capability permissions that a plugin must declare before registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PluginPermission {
    ReadCommandHistory,
    RegisterCommand,
    ProvidePanel,
    RegisterKeybinding,
    RunWorkflow,
}

// INFO: Metadata and declared capability boundaries for an Akssora plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub permissions: Vec<PluginPermission>,
}

// INFO: Command palette action contributed by a plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginCommand {
    pub id: String,
    pub title: String,
    pub description: String,
}

// INFO: Sandboxed UI panel descriptor contributed by a plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginPanel {
    pub id: String,
    pub title: String,
    pub lines: Vec<String>,
}

// INFO: Keybinding action contributed by a plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginKeyAction {
    pub shortcut: String,
    pub command_id: String,
}

// INFO: Sandboxed execution context passed to plugins; isolates terminal core and PTY internals.
#[derive(Clone, Debug)]
pub struct PluginContext {
    granted: HashSet<PluginPermission>,
    recent_commands: Vec<String>,
}

impl PluginContext {
    pub fn new(permissions: &[PluginPermission], recent_commands: Vec<String>) -> Self {
        let granted: HashSet<PluginPermission> = permissions.iter().copied().collect();
        let filtered_cmds = if granted.contains(&PluginPermission::ReadCommandHistory) {
            recent_commands
        } else {
            Vec::new()
        };
        Self {
            granted,
            recent_commands: filtered_cmds,
        }
    }

    pub fn has_permission(&self, perm: PluginPermission) -> bool {
        self.granted.contains(&perm)
    }

    pub fn recent_commands(&self) -> anyhow::Result<&[String]> {
        if !self.has_permission(PluginPermission::ReadCommandHistory) {
            anyhow::bail!("permission denied: ReadCommandHistory not granted");
        }
        Ok(&self.recent_commands)
    }
}

// INFO: Extension trait defining lifecycle callbacks and capability contributions for Akssora plugins.
pub trait AkssoraPlugin: Send + Sync {
    fn manifest(&self) -> PluginManifest;

    fn on_load(&mut self, _ctx: &PluginContext) -> anyhow::Result<()> {
        Ok(())
    }

    fn on_unload(&mut self) -> anyhow::Result<()> {
        Ok(())
    }

    fn commands(&self) -> Vec<PluginCommand> {
        Vec::new()
    }

    fn panels(&self) -> Vec<PluginPanel> {
        Vec::new()
    }

    fn keybindings(&self) -> Vec<PluginKeyAction> {
        Vec::new()
    }

    fn execute_command(
        &mut self,
        _command_id: &str,
        _ctx: &PluginContext,
    ) -> anyhow::Result<String> {
        anyhow::bail!("command not implemented")
    }
}
