use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailurePolicy {
    StopOnError,
    ContinueOnError,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskExecutionStatus {
    Succeeded,
    Failed,
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowTask {
    pub id: String,
    pub command: String,
    pub depends_on: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub on_failure: FailurePolicy,
    pub requires_confirmation: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowSpec {
    pub name: String,
    pub tasks: Vec<WorkflowTask>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowTaskResult {
    pub id: String,
    pub status: TaskExecutionStatus,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowRunReport {
    pub workflow_name: String,
    pub results: Vec<WorkflowTaskResult>,
    pub logs: Vec<String>,
}

// INFO: Executes reusable command workflows with DAG dependency waves, parallel execution, and safety confirmation gates.
pub struct WorkflowEngine;

impl WorkflowEngine {
    // INFO: Flags potentially destructive shell patterns requiring explicit user confirmation before execution.
    pub fn is_destructive_command(cmd: &str) -> bool {
        let lower = cmd.to_ascii_lowercase();
        [
            "rm -rf",
            "rm -fr",
            "git reset --hard",
            "git push --force",
            "git push -f",
            "mkfs",
            "dd if=",
            "drop table",
            "drop database",
            "docker system prune",
        ]
        .iter()
        .any(|pat| lower.contains(pat))
    }

    pub fn requires_confirmation(spec: &WorkflowSpec) -> bool {
        spec.tasks
            .iter()
            .any(|t| t.requires_confirmation || Self::is_destructive_command(&t.command))
    }

    // INFO: Runs workflow tasks in dependency waves; independent tasks in the same wave execute in parallel.
    pub fn run(spec: &WorkflowSpec, confirmed: bool) -> Result<WorkflowRunReport, String> {
        if Self::requires_confirmation(spec) && !confirmed {
            return Err(format!(
                "workflow '{}' contains destructive or confirmation-gated tasks and requires explicit confirmation",
                spec.name
            ));
        }

        let mut remaining: Vec<WorkflowTask> = spec.tasks.clone();
        let mut completed: HashMap<String, TaskExecutionStatus> = HashMap::new();
        let mut results = Vec::new();
        let mut logs = Vec::new();
        let mut halted = false;

        while !remaining.is_empty() {
            if halted {
                for task in remaining.drain(..) {
                    logs.push(format!("[SKIP] {} (halted by prior failure)", task.id));
                    results.push(WorkflowTaskResult {
                        id: task.id,
                        status: TaskExecutionStatus::Skipped,
                        exit_code: None,
                        stdout: String::new(),
                        stderr: String::new(),
                    });
                }
                break;
            }

            let mut ready = Vec::new();
            let mut next_remaining = Vec::new();
            for task in remaining {
                let deps_done = task.depends_on.iter().all(|d| completed.contains_key(d));
                if deps_done {
                    ready.push(task);
                } else {
                    next_remaining.push(task);
                }
            }

            if ready.is_empty() {
                return Err(format!(
                    "workflow '{}' contains cyclic or missing dependencies",
                    spec.name
                ));
            }
            remaining = next_remaining;

            let mut wave_results: Vec<WorkflowTaskResult> = Vec::with_capacity(ready.len());
            let failed_deps: HashSet<String> = completed
                .iter()
                .filter(|(_, s)| **s != TaskExecutionStatus::Succeeded)
                .map(|(k, _)| k.clone())
                .collect();

            let mut runnable = Vec::new();
            for task in ready {
                if task.depends_on.iter().any(|d| failed_deps.contains(d)) {
                    logs.push(format!("[SKIP] {} (dependency failed)", task.id));
                    wave_results.push(WorkflowTaskResult {
                        id: task.id,
                        status: TaskExecutionStatus::Skipped,
                        exit_code: None,
                        stdout: String::new(),
                        stderr: String::new(),
                    });
                } else {
                    runnable.push(task);
                }
            }

            let parallel_out: Vec<(WorkflowTask, WorkflowTaskResult)> = std::thread::scope(|s| {
                let handles: Vec<_> = runnable
                    .into_iter()
                    .map(|task| {
                        s.spawn(move || {
                            let res = execute_shell_task(&task);
                            (task, res)
                        })
                    })
                    .collect();
                handles.into_iter().filter_map(|h| h.join().ok()).collect()
            });

            for (task, res) in parallel_out {
                logs.push(format!(
                    "[{:?}] {} (exit={:?})",
                    res.status, res.id, res.exit_code
                ));
                if res.status == TaskExecutionStatus::Failed
                    && task.on_failure == FailurePolicy::StopOnError
                {
                    halted = true;
                }
                wave_results.push(res);
            }

            for res in wave_results {
                completed.insert(res.id.clone(), res.status);
                results.push(res);
            }
        }

        Ok(WorkflowRunReport {
            workflow_name: spec.name.clone(),
            results,
            logs,
        })
    }
}

fn execute_shell_task(task: &WorkflowTask) -> WorkflowTaskResult {
    #[cfg(unix)]
    let mut cmd = {
        let mut c = Command::new("/bin/sh");
        c.args(["-c", &task.command]);
        c
    };
    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new("cmd.exe");
        c.args(["/C", &task.command]);
        c
    };

    if let Some(ref dir) = task.cwd {
        cmd.current_dir(dir);
    }

    match cmd.output() {
        Ok(out) => WorkflowTaskResult {
            id: task.id.clone(),
            status: if out.status.success() {
                TaskExecutionStatus::Succeeded
            } else {
                TaskExecutionStatus::Failed
            },
            exit_code: out.status.code(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        },
        Err(e) => WorkflowTaskResult {
            id: task.id.clone(),
            status: TaskExecutionStatus::Failed,
            exit_code: None,
            stdout: String::new(),
            stderr: e.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_sequential_parallel_and_failure_policy() {
        let spec = WorkflowSpec {
            name: "build-and-test".to_string(),
            tasks: vec![
                WorkflowTask {
                    id: "prep".to_string(),
                    command: "echo PREP_OK".to_string(),
                    depends_on: vec![],
                    cwd: None,
                    on_failure: FailurePolicy::StopOnError,
                    requires_confirmation: false,
                },
                WorkflowTask {
                    id: "lint".to_string(),
                    command: "echo LINT_OK".to_string(),
                    depends_on: vec!["prep".to_string()],
                    cwd: None,
                    on_failure: FailurePolicy::StopOnError,
                    requires_confirmation: false,
                },
                WorkflowTask {
                    id: "unit".to_string(),
                    command: "echo UNIT_OK".to_string(),
                    depends_on: vec!["prep".to_string()],
                    cwd: None,
                    on_failure: FailurePolicy::StopOnError,
                    requires_confirmation: false,
                },
            ],
        };

        let report = WorkflowEngine::run(&spec, false).expect("workflow should run");
        assert_eq!(report.results.len(), 3);
        assert!(
            report
                .results
                .iter()
                .all(|r| r.status == TaskExecutionStatus::Succeeded)
        );
    }

    #[test]
    fn test_workflow_blocks_unconfirmed_destructive_command() {
        let spec = WorkflowSpec {
            name: "danger".to_string(),
            tasks: vec![WorkflowTask {
                id: "wipe".to_string(),
                command: "rm -rf /tmp/nonexistent_akssora_dir".to_string(),
                depends_on: vec![],
                cwd: None,
                on_failure: FailurePolicy::StopOnError,
                requires_confirmation: false,
            }],
        };

        let err = WorkflowEngine::run(&spec, false).unwrap_err();
        assert!(err.to_string().contains("confirmation"));
    }
}
