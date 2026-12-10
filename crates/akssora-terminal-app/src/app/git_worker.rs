use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use akssora_git::{
    BranchInfo, CommitDetail, CommitInfo, CommitSearchFilter, ContributorInfo, FileBlame,
    FileRevision, GraphRow, LineRevision, RemoteInfo, RepoOverview, StashInfo, TagInfo,
    WorktreeInfo, blame_file, compute_commit_graph, list_branches_detailed, list_remotes,
    list_stashes, list_tags, list_worktrees, load_commit_detail, load_commit_history,
    load_contributors, load_file_history, load_line_history, load_repo_overview,
};

// INFO: Background Git intelligence requests dispatched from the UI thread.
#[derive(Clone, Debug)]
pub enum GitIntelRequest {
    RefreshRepo {
        generation: u64,
        repo_root: PathBuf,
        history_limit: usize,
        search_query: String,
    },
    BlameFile {
        generation: u64,
        repo_root: PathBuf,
        file_path: PathBuf,
    },
    FileHistory {
        generation: u64,
        repo_root: PathBuf,
        file_path: PathBuf,
        limit: usize,
    },
    LineHistory {
        generation: u64,
        repo_root: PathBuf,
        file_path: PathBuf,
        start_line: usize,
        end_line: usize,
        limit: usize,
    },
    CommitDetail {
        generation: u64,
        repo_root: PathBuf,
        sha: String,
    },
    InvalidateCaches,
}

// INFO: Background Git intelligence responses delivered back to the UI thread.
#[derive(Clone, Debug)]
pub enum GitIntelResponse {
    RepoRefreshed {
        generation: u64,
        repo_root: PathBuf,
        overview: Option<RepoOverview>,
        branches: Vec<BranchInfo>,
        remotes: Vec<RemoteInfo>,
        tags: Vec<TagInfo>,
        stashes: Vec<StashInfo>,
        worktrees: Vec<WorktreeInfo>,
        history: Vec<CommitInfo>,
        graph_rows: Vec<GraphRow>,
        contributors: Vec<ContributorInfo>,
    },
    FileBlamed {
        generation: u64,
        file_path: PathBuf,
        blame: Option<FileBlame>,
    },
    FileHistoryLoaded {
        generation: u64,
        file_path: PathBuf,
        revisions: Vec<FileRevision>,
    },
    LineHistoryLoaded {
        generation: u64,
        file_path: PathBuf,
        revisions: Vec<LineRevision>,
    },
    CommitDetailLoaded {
        generation: u64,
        detail: Option<CommitDetail>,
    },
}

// INFO: Dedicated background worker isolating Git CLI blame, log, graph, and ref queries from the UI thread.
pub struct GitIntelligenceWorker {
    request_tx: Option<Sender<GitIntelRequest>>,
    response_rx: Receiver<GitIntelResponse>,
    waker: Option<Arc<dyn Fn() + Send + Sync>>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Default for GitIntelligenceWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl GitIntelligenceWorker {
    pub fn new() -> Self {
        let (req_tx, req_rx) = channel::<GitIntelRequest>();
        let (res_tx, res_rx) = channel::<GitIntelResponse>();

        let handle = thread::Builder::new()
            .name("akssora-git-intel-worker".to_string())
            .spawn(move || {
                let mut blame_cache: HashMap<PathBuf, FileBlame> = HashMap::new();
                while let Ok(req) = req_rx.recv() {
                    let resp = match req {
                        GitIntelRequest::InvalidateCaches => {
                            blame_cache.clear();
                            continue;
                        }
                        GitIntelRequest::RefreshRepo {
                            generation,
                            repo_root,
                            history_limit,
                            search_query,
                        } => {
                            blame_cache.clear();
                            let overview = load_repo_overview(&repo_root);
                            let branches = list_branches_detailed(&repo_root);
                            let remotes = list_remotes(&repo_root);
                            let tags = list_tags(&repo_root);
                            let stashes = list_stashes(&repo_root);
                            let worktrees = list_worktrees(&repo_root);
                            let filter = CommitSearchFilter {
                                query: search_query,
                                limit: history_limit.max(50),
                                ..Default::default()
                            };
                            let history = load_commit_history(&repo_root, &filter);
                            let head_sha = overview.as_ref().map(|o| o.head_sha.as_str());
                            let graph_rows = compute_commit_graph(&history, head_sha);
                            let contributors = load_contributors(&repo_root, 1000);
                            GitIntelResponse::RepoRefreshed {
                                generation,
                                repo_root,
                                overview,
                                branches,
                                remotes,
                                tags,
                                stashes,
                                worktrees,
                                history,
                                graph_rows,
                                contributors,
                            }
                        }
                        GitIntelRequest::BlameFile {
                            generation,
                            repo_root,
                            file_path,
                        } => {
                            let blame = if let Some(cached) = blame_cache.get(&file_path) {
                                Some(cached.clone())
                            } else {
                                let loaded = blame_file(&repo_root, &file_path);
                                if let Some(ref b) = loaded {
                                    if blame_cache.len() > 64 {
                                        blame_cache.clear();
                                    }
                                    blame_cache.insert(file_path.clone(), b.clone());
                                }
                                loaded
                            };
                            GitIntelResponse::FileBlamed {
                                generation,
                                file_path,
                                blame,
                            }
                        }
                        GitIntelRequest::FileHistory {
                            generation,
                            repo_root,
                            file_path,
                            limit,
                        } => {
                            let revisions = load_file_history(&repo_root, &file_path, limit);
                            GitIntelResponse::FileHistoryLoaded {
                                generation,
                                file_path,
                                revisions,
                            }
                        }
                        GitIntelRequest::LineHistory {
                            generation,
                            repo_root,
                            file_path,
                            start_line,
                            end_line,
                            limit,
                        } => {
                            let revisions = load_line_history(
                                &repo_root, &file_path, start_line, end_line, limit,
                            );
                            GitIntelResponse::LineHistoryLoaded {
                                generation,
                                file_path,
                                revisions,
                            }
                        }
                        GitIntelRequest::CommitDetail {
                            generation,
                            repo_root,
                            sha,
                        } => {
                            let detail = load_commit_detail(&repo_root, &sha);
                            GitIntelResponse::CommitDetailLoaded { generation, detail }
                        }
                    };

                    if res_tx.send(resp).is_err() {
                        break;
                    }
                }
            })
            .expect("Failed to spawn git intelligence worker thread");

        Self {
            request_tx: Some(req_tx),
            response_rx: res_rx,
            waker: None,
            handle: Some(handle),
        }
    }

    pub fn set_waker(&mut self, waker: Arc<dyn Fn() + Send + Sync>) {
        self.waker = Some(waker);
    }

    pub fn send(&self, req: GitIntelRequest) {
        if let Some(ref tx) = self.request_tx {
            let _ = tx.send(req);
        }
        if let Some(ref waker) = self.waker {
            waker();
        }
    }

    pub fn poll(&self) -> Option<GitIntelResponse> {
        self.response_rx.try_recv().ok()
    }
}

impl Drop for GitIntelligenceWorker {
    fn drop(&mut self) {
        self.request_tx.take();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}
