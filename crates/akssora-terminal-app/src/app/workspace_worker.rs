use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use akssora_git::{GitInspector, GitRepoStatus};

use super::session_tracker::{detect_git_info, inspect_process_state};

// INFO: Cached per-pane process and git metadata computed off the UI thread.
#[derive(Clone, Debug)]
pub struct PaneProcessInfo {
    pub cwd: Option<PathBuf>,
    pub active_cmd: Option<String>,
    pub project_name: String,
    pub git_branch: Option<String>,
}

// INFO: Request dispatched to the background workspace worker for non-blocking git and /proc inspection.
#[derive(Clone, Debug)]
pub struct WorkspaceRequest {
    pub generation: u64,
    pub repo_root: PathBuf,
    pub pane_pids: Vec<(u64, Option<u32>)>,
    pub active_pane_id: Option<u64>,
    pub refresh_git: bool,
}

// INFO: Result delivered back to the UI thread from the background workspace worker.
#[derive(Clone, Debug)]
pub struct WorkspaceResponse {
    pub generation: u64,
    pub repo_root: PathBuf,
    pub git_status: Option<Option<GitRepoStatus>>,
    pub pane_states: HashMap<u64, PaneProcessInfo>,
    pub active_cwd: Option<PathBuf>,
}

// INFO: Dedicated background worker isolating git status and /proc inspection from the winit UI thread.
pub struct WorkspaceWorker {
    request_tx: Option<Sender<WorkspaceRequest>>,
    response_rx: Receiver<WorkspaceResponse>,
    waker: Option<Arc<dyn Fn() + Send + Sync>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Default for WorkspaceWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceWorker {
    pub fn new() -> Self {
        let (req_tx, req_rx) = channel::<WorkspaceRequest>();
        let (res_tx, res_rx) = channel::<WorkspaceResponse>();

        let handle = thread::Builder::new()
            .name("akssora-workspace-worker".to_string())
            .spawn(move || {
                while let Ok(mut req) = req_rx.recv() {
                    while let Ok(newer) = req_rx.try_recv() {
                        req = newer;
                    }

                    let git_status = if req.refresh_git {
                        Some(GitInspector::status(&req.repo_root))
                    } else {
                        None
                    };

                    let mut pane_states = HashMap::with_capacity(req.pane_pids.len());
                    let mut active_cwd = None;
                    for (pane_id, pid) in req.pane_pids {
                        let (cwd, active_cmd) = inspect_process_state(pid);
                        if Some(pane_id) == req.active_pane_id {
                            active_cwd = cwd.clone();
                        }
                        let (project_name, git_branch) = if let Some(ref c) = cwd {
                            detect_git_info(c)
                        } else {
                            (String::new(), None)
                        };
                        pane_states.insert(
                            pane_id,
                            PaneProcessInfo {
                                cwd,
                                active_cmd,
                                project_name,
                                git_branch,
                            },
                        );
                    }

                    let resp = WorkspaceResponse {
                        generation: req.generation,
                        repo_root: req.repo_root,
                        git_status,
                        pane_states,
                        active_cwd,
                    };
                    if res_tx.send(resp).is_err() {
                        break;
                    }
                }
            })
            .ok();

        Self {
            request_tx: Some(req_tx),
            response_rx: res_rx,
            waker: None,
            handle,
        }
    }

    pub fn set_waker(&mut self, waker: Arc<dyn Fn() + Send + Sync>) {
        self.waker = Some(waker);
    }

    pub fn request(&self, req: WorkspaceRequest) {
        if let Some(ref tx) = self.request_tx {
            let _ = tx.send(req);
        }
    }

    pub fn poll(&self) -> Option<WorkspaceResponse> {
        let mut latest = None;
        while let Ok(resp) = self.response_rx.try_recv() {
            latest = Some(resp);
        }
        if latest.is_some()
            && let Some(ref wake) = self.waker
        {
            wake();
        }
        latest
    }
}

impl Drop for WorkspaceWorker {
    fn drop(&mut self) {
        self.request_tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn test_workspace_worker_coalesces_and_returns_latest_generation() {
        let worker = WorkspaceWorker::new();
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        worker.request(WorkspaceRequest {
            generation: 1,
            repo_root: cwd.clone(),
            pane_pids: vec![(10, Some(std::process::id()))],
            active_pane_id: Some(10),
            refresh_git: false,
        });
        worker.request(WorkspaceRequest {
            generation: 2,
            repo_root: cwd,
            pane_pids: vec![(10, Some(std::process::id()))],
            active_pane_id: Some(10),
            refresh_git: true,
        });

        let deadline = Instant::now() + Duration::from_secs(3);
        let mut got = None;
        while Instant::now() < deadline {
            if let Some(resp) = worker.poll() {
                got = Some(resp);
                if got.as_ref().is_some_and(|r| r.generation == 2) {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }

        let resp = got.expect("worker should deliver response");
        assert_eq!(resp.generation, 2);
        assert!(resp.pane_states.contains_key(&10));
        assert!(resp.active_cwd.is_some());
    }
}
