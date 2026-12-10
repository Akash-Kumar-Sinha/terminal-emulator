use std::path::{Path, PathBuf};
use std::process::Command;

use crate::branch::GitInspector;

const FIELD_SEP: &str = "\x1f";

// INFO: High-level repository summary for the Git sidebar header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RepoOverview {
    pub repo_name: String,
    pub repo_root: PathBuf,
    pub branch: String,
    pub head_sha: String,
    pub is_detached: bool,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub staged_count: usize,
    pub unstaged_count: usize,
    pub untracked_count: usize,
    pub conflict_count: usize,
    pub last_commit_sha: String,
    pub last_commit_summary: String,
    pub last_commit_author: String,
    pub last_commit_time: i64,
}

// INFO: Local or remote branch metadata including tracking and ahead/behind counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchInfo {
    pub name: String,
    pub is_current: bool,
    pub is_remote: bool,
    pub remote_name: Option<String>,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub last_sha: String,
    pub last_summary: String,
    pub last_timestamp: i64,
}

// INFO: Configured Git remote with credential-redacted fetch and push URLs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteInfo {
    pub name: String,
    pub fetch_url: String,
    pub push_url: String,
}

// INFO: Tag entry distinguishing lightweight and annotated tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagInfo {
    pub name: String,
    pub sha: String,
    pub is_annotated: bool,
    pub tagger: String,
    pub message: String,
    pub timestamp: i64,
}

// INFO: Stash entry from `git stash list`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StashInfo {
    pub index: usize,
    pub ref_name: String,
    pub message: String,
    pub branch: String,
    pub timestamp: i64,
}

// INFO: Worktree entry from `git worktree list --porcelain`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeInfo {
    pub path: PathBuf,
    pub head_sha: String,
    pub branch: Option<String>,
    pub is_main: bool,
    pub is_detached: bool,
    pub is_bare: bool,
}

// INFO: Supported remote Git hosting providers for URL generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteProvider {
    GitHub,
    GitLab,
    Bitbucket,
    Gitea,
    Generic,
}

impl RemoteProvider {
    // INFO: Detects provider and normalized HTTPS base URL from a fetch/push remote URL.
    pub fn parse_remote_url(raw_url: &str) -> Option<(Self, String)> {
        let clean = redact_url_credentials(raw_url.trim());
        let https_base = if let Some(rest) = clean.strip_prefix("git@") {
            let (host, path) = rest.split_once(':')?;
            format!("https://{}/{}", host, path.trim_end_matches(".git"))
        } else if let Some(rest) = clean.strip_prefix("ssh://git@") {
            let (host, path) = rest.split_once('/')?;
            format!("https://{}/{}", host, path.trim_end_matches(".git"))
        } else if clean.starts_with("https://") || clean.starts_with("http://") {
            clean.trim_end_matches(".git").to_string()
        } else {
            return None;
        };

        let lower = https_base.to_ascii_lowercase();
        let provider = if lower.contains("github.com") {
            Self::GitHub
        } else if lower.contains("gitlab") {
            Self::GitLab
        } else if lower.contains("bitbucket") {
            Self::Bitbucket
        } else if lower.contains("gitea") || lower.contains("codeberg.org") {
            Self::Gitea
        } else {
            Self::Generic
        };

        Some((provider, https_base))
    }

    pub fn commit_url(&self, base_url: &str, sha: &str) -> String {
        let base = base_url.trim_end_matches('/');
        match self {
            Self::GitLab => format!("{base}/-/commit/{sha}"),
            Self::Bitbucket => format!("{base}/commits/{sha}"),
            Self::GitHub | Self::Gitea | Self::Generic => format!("{base}/commit/{sha}"),
        }
    }

    pub fn file_url(
        &self,
        base_url: &str,
        rev: &str,
        rel_path: &str,
        line: Option<usize>,
    ) -> String {
        let base = base_url.trim_end_matches('/');
        let path = rel_path.trim_start_matches('/');
        let base_file = match self {
            Self::GitLab => format!("{base}/-/blob/{rev}/{path}"),
            Self::Bitbucket => format!("{base}/src/{rev}/{path}"),
            Self::GitHub | Self::Gitea | Self::Generic => format!("{base}/blob/{rev}/{path}"),
        };
        if let Some(ln) = line {
            match self {
                Self::Bitbucket => format!("{base_file}#lines-{ln}"),
                _ => format!("{base_file}#L{ln}"),
            }
        } else {
            base_file
        }
    }
}

// INFO: Redacts embedded HTTP(S) username/password/token credentials from remote URLs.
pub fn redact_url_credentials(url: &str) -> String {
    if let Some(scheme_end) = url.find("://") {
        let scheme = &url[..scheme_end + 3];
        let rest = &url[scheme_end + 3..];
        if let Some(at_pos) = rest.find('@') {
            let host_and_path = &rest[at_pos + 1..];
            return format!("{scheme}{host_and_path}");
        }
    }
    url.to_string()
}

// INFO: Loads a comprehensive repository overview for the Git sidebar.
pub fn load_repo_overview(path: impl AsRef<Path>) -> Option<RepoOverview> {
    let repo_root = GitInspector::repo_root(path.as_ref())?;
    let repo_name = repo_root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "repository".to_string());

    let branch_out = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(&repo_root)
        .output()
        .ok();
    let branch_raw = branch_out
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "HEAD".to_string());
    let is_detached = branch_raw == "HEAD";

    let head_sha = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(&repo_root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let (upstream, ahead, behind) = read_upstream_ahead_behind(&repo_root);
    let (staged_count, unstaged_count, untracked_count, conflict_count) =
        read_status_counts(&repo_root);
    let (last_commit_sha, last_commit_summary, last_commit_author, last_commit_time) =
        read_last_commit(&repo_root);

    Some(RepoOverview {
        repo_name,
        repo_root,
        branch: if is_detached {
            format!("detached@{head_sha}")
        } else {
            branch_raw
        },
        head_sha,
        is_detached,
        upstream,
        ahead,
        behind,
        staged_count,
        unstaged_count,
        untracked_count,
        conflict_count,
        last_commit_sha,
        last_commit_summary,
        last_commit_author,
        last_commit_time,
    })
}

fn read_upstream_ahead_behind(repo_root: &Path) -> (Option<String>, usize, usize) {
    let up_out = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])
        .current_dir(repo_root)
        .output()
        .ok();
    let Some(upstream) = up_out
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
    else {
        return (None, 0, 0);
    };

    let counts = Command::new("git")
        .args(["rev-list", "--left-right", "--count", "HEAD...@{u}"])
        .current_dir(repo_root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let mut parts = counts.split_whitespace();
    let ahead = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let behind = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (Some(upstream), ahead, behind)
}

fn read_status_counts(repo_root: &Path) -> (usize, usize, usize, usize) {
    let Ok(output) = Command::new("git")
        .args(["status", "--porcelain=v1"])
        .current_dir(repo_root)
        .output()
    else {
        return (0, 0, 0, 0);
    };
    if !output.status.success() {
        return (0, 0, 0, 0);
    }

    let mut staged = 0usize;
    let mut unstaged = 0usize;
    let mut untracked = 0usize;
    let mut conflict = 0usize;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let bytes = line.as_bytes();
        if bytes.len() < 2 {
            continue;
        }
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        if x == '?' && y == '?' {
            untracked += 1;
            continue;
        }
        if x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D') {
            conflict += 1;
            continue;
        }
        if x != ' ' {
            staged += 1;
        }
        if y != ' ' {
            unstaged += 1;
        }
    }
    (staged, unstaged, untracked, conflict)
}

fn read_last_commit(repo_root: &Path) -> (String, String, String, i64) {
    let format_arg = format!("--format=%h{f}%s{f}%an{f}%at", f = FIELD_SEP);
    let Ok(output) = Command::new("git")
        .arg("log")
        .arg("-n1")
        .arg(&format_arg)
        .current_dir(repo_root)
        .output()
    else {
        return (String::new(), String::new(), String::new(), 0);
    };
    if !output.status.success() {
        return (String::new(), String::new(), String::new(), 0);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = text.trim().split(FIELD_SEP).collect();
    if parts.len() < 4 {
        return (String::new(), String::new(), String::new(), 0);
    }
    (
        parts[0].to_string(),
        parts[1].to_string(),
        parts[2].to_string(),
        parts[3].parse().unwrap_or(0),
    )
}

// INFO: Lists local and remote branches with tracking metadata and latest commit details.
pub fn list_branches_detailed(repo_root: impl AsRef<Path>) -> Vec<BranchInfo> {
    let repo_root = repo_root.as_ref();
    let format_arg = format!(
        "--format=%(HEAD){f}%(refname:short){f}%(refname){f}%(upstream:short){f}%(upstream:track){f}%(objectname:short){f}%(contents:subject){f}%(committerdate:unix)",
        f = FIELD_SEP
    );
    let Ok(output) = Command::new("git")
        .arg("for-each-ref")
        .arg("--sort=-committerdate")
        .arg(&format_arg)
        .arg("refs/heads")
        .arg("refs/remotes")
        .current_dir(repo_root)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut branches = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let parts: Vec<&str> = line.split(FIELD_SEP).collect();
        if parts.len() < 8 {
            continue;
        }
        let is_current = parts[0].trim() == "*";
        let name = parts[1].trim().to_string();
        let full_ref = parts[2].trim();
        let is_remote = full_ref.starts_with("refs/remotes/");
        if is_remote && name.ends_with("/HEAD") {
            continue;
        }
        let remote_name = if is_remote {
            name.split('/').next().map(ToString::to_string)
        } else {
            None
        };
        let upstream = Some(parts[3].trim().to_string()).filter(|s| !s.is_empty());
        let (ahead, behind) = parse_track_counts(parts[4]);
        let last_sha = parts[5].trim().to_string();
        let last_summary = parts[6].trim().to_string();
        let last_timestamp = parts[7].trim().parse().unwrap_or(0);

        branches.push(BranchInfo {
            name,
            is_current,
            is_remote,
            remote_name,
            upstream,
            ahead,
            behind,
            last_sha,
            last_summary,
            last_timestamp,
        });
    }
    branches
}

fn parse_track_counts(track: &str) -> (usize, usize) {
    let mut ahead = 0usize;
    let mut behind = 0usize;
    let inner = track.trim().trim_matches(|c| c == '[' || c == ']');
    for part in inner.split(',') {
        let p = part.trim();
        if let Some(num) = p.strip_prefix("ahead ") {
            ahead = num.trim().parse().unwrap_or(0);
        } else if let Some(num) = p.strip_prefix("behind ") {
            behind = num.trim().parse().unwrap_or(0);
        }
    }
    (ahead, behind)
}

// INFO: Lists configured Git remotes with credential-redacted fetch/push URLs.
pub fn list_remotes(repo_root: impl AsRef<Path>) -> Vec<RemoteInfo> {
    let Ok(output) = Command::new("git")
        .args(["remote", "-v"])
        .current_dir(repo_root.as_ref())
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut remotes: Vec<RemoteInfo> = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut parts = line.split_whitespace();
        let (Some(name), Some(url), Some(kind)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let redacted = redact_url_credentials(url);
        if let Some(existing) = remotes.iter_mut().find(|r| r.name == name) {
            if kind.contains("push") {
                existing.push_url = redacted;
            } else {
                existing.fetch_url = redacted;
            }
        } else {
            remotes.push(RemoteInfo {
                name: name.to_string(),
                fetch_url: redacted.clone(),
                push_url: redacted,
            });
        }
    }
    remotes
}

// INFO: Lists tags sorted by creation/commit date descending.
pub fn list_tags(repo_root: impl AsRef<Path>) -> Vec<TagInfo> {
    let format_arg = format!(
        "--format=%(refname:short){f}%(objectname:short){f}%(objecttype){f}%(taggername){f}%(contents:subject){f}%(creatordate:unix)",
        f = FIELD_SEP
    );
    let Ok(output) = Command::new("git")
        .arg("for-each-ref")
        .arg("--sort=-creatordate")
        .arg(&format_arg)
        .arg("refs/tags")
        .current_dir(repo_root.as_ref())
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut tags = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let parts: Vec<&str> = line.split(FIELD_SEP).collect();
        if parts.len() < 6 {
            continue;
        }
        tags.push(TagInfo {
            name: parts[0].trim().to_string(),
            sha: parts[1].trim().to_string(),
            is_annotated: parts[2].trim() == "tag",
            tagger: parts[3].trim().to_string(),
            message: parts[4].trim().to_string(),
            timestamp: parts[5].trim().parse().unwrap_or(0),
        });
    }
    tags
}

// INFO: Lists stashes from `git stash list`.
pub fn list_stashes(repo_root: impl AsRef<Path>) -> Vec<StashInfo> {
    let format_arg = format!("--format=%gd{f}%gs{f}%at", f = FIELD_SEP);
    let Ok(output) = Command::new("git")
        .arg("stash")
        .arg("list")
        .arg(&format_arg)
        .current_dir(repo_root.as_ref())
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut stashes = Vec::new();
    for (idx, line) in String::from_utf8_lossy(&output.stdout).lines().enumerate() {
        let parts: Vec<&str> = line.split(FIELD_SEP).collect();
        if parts.len() < 3 {
            continue;
        }
        let ref_name = parts[0].trim().to_string();
        let raw_msg = parts[1].trim();
        let (branch, message) = if let Some(rest) = raw_msg.strip_prefix("WIP on ") {
            if let Some((b, m)) = rest.split_once(':') {
                (b.trim().to_string(), m.trim().to_string())
            } else {
                (String::new(), raw_msg.to_string())
            }
        } else if let Some(rest) = raw_msg.strip_prefix("On ") {
            if let Some((b, m)) = rest.split_once(':') {
                (b.trim().to_string(), m.trim().to_string())
            } else {
                (String::new(), raw_msg.to_string())
            }
        } else {
            (String::new(), raw_msg.to_string())
        };
        let timestamp = parts[2].trim().parse().unwrap_or(0);
        stashes.push(StashInfo {
            index: idx,
            ref_name,
            message,
            branch,
            timestamp,
        });
    }
    stashes
}

// INFO: Lists linked and main worktrees from `git worktree list --porcelain`.
pub fn list_worktrees(repo_root: impl AsRef<Path>) -> Vec<WorktreeInfo> {
    let Ok(output) = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(repo_root.as_ref())
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut worktrees = Vec::new();
    let mut cur: Option<WorktreeInfo> = None;
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(wt) = cur.take() {
                worktrees.push(wt);
            }
            continue;
        }
        if let Some(path_str) = trimmed.strip_prefix("worktree ") {
            if let Some(wt) = cur.take() {
                worktrees.push(wt);
            }
            cur = Some(WorktreeInfo {
                path: PathBuf::from(path_str),
                head_sha: String::new(),
                branch: None,
                is_main: worktrees.is_empty(),
                is_detached: false,
                is_bare: false,
            });
        } else if let Some(wt) = cur.as_mut() {
            if let Some(sha) = trimmed.strip_prefix("HEAD ") {
                wt.head_sha = sha.chars().take(7).collect();
            } else if let Some(b) = trimmed.strip_prefix("branch ") {
                wt.branch = Some(b.strip_prefix("refs/heads/").unwrap_or(b).to_string());
            } else if trimmed == "detached" {
                wt.is_detached = true;
            } else if trimmed == "bare" {
                wt.is_bare = true;
            }
        }
    }
    if let Some(wt) = cur {
        worktrees.push(wt);
    }
    worktrees
}

fn run_git_op(repo_root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("Failed to execute git {}: {e}", args.first().unwrap_or(&"")))?;
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Ok(if !stdout.is_empty() { stdout } else { stderr })
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Err(if !stderr.is_empty() { stderr } else { stdout })
    }
}

pub fn create_branch(
    repo_root: impl AsRef<Path>,
    name: &str,
    start_point: Option<&str>,
) -> Result<String, String> {
    let mut args = vec!["checkout", "-b", name];
    if let Some(sp) = start_point {
        args.push(sp);
    }
    run_git_op(repo_root.as_ref(), &args)
}

pub fn delete_branch(
    repo_root: impl AsRef<Path>,
    name: &str,
    force: bool,
) -> Result<String, String> {
    let flag = if force { "-D" } else { "-d" };
    run_git_op(repo_root.as_ref(), &["branch", flag, name])
}

pub fn rename_branch(
    repo_root: impl AsRef<Path>,
    old_name: &str,
    new_name: &str,
) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["branch", "-m", old_name, new_name])
}

pub fn merge_branch(repo_root: impl AsRef<Path>, branch: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["merge", branch])
}

pub fn rebase_branch(repo_root: impl AsRef<Path>, onto: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["rebase", onto])
}

pub fn cherry_pick(repo_root: impl AsRef<Path>, sha: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["cherry-pick", sha])
}

pub fn revert_commit(repo_root: impl AsRef<Path>, sha: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["revert", "--no-edit", sha])
}

pub fn fetch_remote(repo_root: impl AsRef<Path>, remote: Option<&str>) -> Result<String, String> {
    match remote {
        Some(r) => run_git_op(repo_root.as_ref(), &["fetch", r]),
        None => run_git_op(repo_root.as_ref(), &["fetch", "--all"]),
    }
}

pub fn pull_remote(repo_root: impl AsRef<Path>) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["pull"])
}

pub fn prune_remote(repo_root: impl AsRef<Path>, remote: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["remote", "prune", remote])
}

pub fn add_remote(repo_root: impl AsRef<Path>, name: &str, url: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["remote", "add", name, url])
}

pub fn remove_remote(repo_root: impl AsRef<Path>, name: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["remote", "remove", name])
}

pub fn create_tag(
    repo_root: impl AsRef<Path>,
    name: &str,
    target: Option<&str>,
    message: Option<&str>,
) -> Result<String, String> {
    let mut args = vec!["tag"];
    if let Some(msg) = message
        && !msg.trim().is_empty()
    {
        args.push("-a");
        args.push(name);
        args.push("-m");
        args.push(msg);
    } else {
        args.push(name);
    }
    if let Some(t) = target {
        args.push(t);
    }
    run_git_op(repo_root.as_ref(), &args)
}

pub fn delete_tag(repo_root: impl AsRef<Path>, name: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["tag", "-d", name])
}

pub fn stash_save(
    repo_root: impl AsRef<Path>,
    message: Option<&str>,
    include_untracked: bool,
) -> Result<String, String> {
    let mut args = vec!["stash", "push"];
    if include_untracked {
        args.push("-u");
    }
    if let Some(m) = message
        && !m.trim().is_empty()
    {
        args.push("-m");
        args.push(m);
    }
    run_git_op(repo_root.as_ref(), &args)
}

pub fn stash_apply(repo_root: impl AsRef<Path>, ref_name: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["stash", "apply", ref_name])
}

pub fn stash_pop(repo_root: impl AsRef<Path>, ref_name: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["stash", "pop", ref_name])
}

pub fn stash_drop(repo_root: impl AsRef<Path>, ref_name: &str) -> Result<String, String> {
    run_git_op(repo_root.as_ref(), &["stash", "drop", ref_name])
}

pub fn add_worktree(
    repo_root: impl AsRef<Path>,
    path: &Path,
    branch: Option<&str>,
) -> Result<String, String> {
    let path_str = path.to_string_lossy();
    let mut args = vec!["worktree", "add", path_str.as_ref()];
    if let Some(b) = branch {
        args.push(b);
    }
    run_git_op(repo_root.as_ref(), &args)
}

pub fn remove_worktree(repo_root: impl AsRef<Path>, path: &Path) -> Result<String, String> {
    let path_str = path.to_string_lossy();
    run_git_op(
        repo_root.as_ref(),
        &["worktree", "remove", path_str.as_ref()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_redact_url_credentials() {
        assert_eq!(
            redact_url_credentials("https://user:ghp_secret@github.com/org/repo.git"),
            "https://github.com/org/repo.git"
        );
        assert_eq!(
            redact_url_credentials("git@github.com:org/repo.git"),
            "git@github.com:org/repo.git"
        );
    }

    #[test]
    fn test_remote_provider_urls() {
        let (prov, base) =
            RemoteProvider::parse_remote_url("git@github.com:akssora/terminal.git").unwrap();
        assert_eq!(prov, RemoteProvider::GitHub);
        assert_eq!(base, "https://github.com/akssora/terminal");
        assert_eq!(
            prov.commit_url(&base, "abc123"),
            "https://github.com/akssora/terminal/commit/abc123"
        );
        assert_eq!(
            prov.file_url(&base, "main", "src/lib.rs", Some(42)),
            "https://github.com/akssora/terminal/blob/main/src/lib.rs#L42"
        );
    }
}
