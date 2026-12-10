use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use crate::repo_diff::{FileDiff, RepoDiff, parse_unified_diff};

// INFO: Summary metadata for a single Git commit in history and graph views.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitInfo {
    pub sha: String,
    pub short_sha: String,
    pub parents: Vec<String>,
    pub author: String,
    pub author_email: String,
    pub timestamp: i64,
    pub summary: String,
    pub decorations: Vec<String>,
    pub files_changed: usize,
    pub additions: usize,
    pub deletions: usize,
}

// INFO: Changed file entry inside a commit detail view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitChangedFile {
    pub path: String,
    pub status: String,
    pub additions: usize,
    pub deletions: usize,
}

// INFO: Full commit inspection payload including body, changed files, and unified diff.
#[derive(Clone, Debug, Default)]
pub struct CommitDetail {
    pub sha: String,
    pub short_sha: String,
    pub parents: Vec<String>,
    pub author: String,
    pub author_email: String,
    pub committer: String,
    pub timestamp: i64,
    pub subject: String,
    pub body: String,
    pub changed_files: Vec<CommitChangedFile>,
    pub diff: RepoDiff,
}

// INFO: Search and pagination criteria for repository commit queries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommitSearchFilter {
    pub query: String,
    pub author: Option<String>,
    pub branch: Option<String>,
    pub file_path: Option<String>,
    pub since: Option<String>,
    pub until: Option<String>,
    pub skip: usize,
    pub limit: usize,
}

// INFO: Graph lane layout node computed for a commit row in the interactive commit graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphRow {
    pub commit: CommitInfo,
    pub lane: usize,
    pub max_lanes: usize,
    pub parent_lanes: Vec<usize>,
    pub passing_lanes: Vec<usize>,
    pub is_head: bool,
}

// INFO: Historical revision entry for a single file (`git log --follow`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRevision {
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub timestamp: i64,
    pub summary: String,
    pub path: String,
    pub additions: usize,
    pub deletions: usize,
}

// INFO: Historical revision entry for a specific line range (`git log -L`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRevision {
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub timestamp: i64,
    pub summary: String,
    pub patch_lines: Vec<String>,
}

// INFO: Aggregated contributor statistics from actual commit history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContributorInfo {
    pub name: String,
    pub email: String,
    pub commit_count: usize,
    pub last_timestamp: i64,
}

const FIELD_SEP: &str = "\x1f";
const RECORD_SEP: &str = "\x1e";

// INFO: Loads paginated and filtered commit history using `git log`.
pub fn load_commit_history(
    repo_root: impl AsRef<Path>,
    filter: &CommitSearchFilter,
) -> Vec<CommitInfo> {
    let repo_root = repo_root.as_ref();
    let limit = if filter.limit == 0 { 100 } else { filter.limit };
    let format_arg = format!(
        "--format=%H{f}%h{f}%P{f}%an{f}%ae{f}%at{f}%s{f}%D{r}",
        f = FIELD_SEP,
        r = RECORD_SEP
    );

    let mut cmd = Command::new("git");
    cmd.arg("log")
        .arg(&format_arg)
        .arg(format!("--max-count={}", limit))
        .arg(format!("--skip={}", filter.skip))
        .arg("--shortstat");

    if let Some(ref branch) = filter.branch
        && !branch.trim().is_empty()
    {
        cmd.arg(branch.trim());
    } else {
        cmd.arg("--all");
    }

    if !filter.query.trim().is_empty() {
        let q = filter.query.trim();
        cmd.arg(format!("--grep={}", q));
        cmd.arg("-i");
    }

    if let Some(ref author) = filter.author
        && !author.trim().is_empty()
    {
        cmd.arg(format!("--author={}", author.trim()));
    }
    if let Some(ref since) = filter.since
        && !since.trim().is_empty()
    {
        cmd.arg(format!("--since={}", since.trim()));
    }
    if let Some(ref until) = filter.until
        && !until.trim().is_empty()
    {
        cmd.arg(format!("--until={}", until.trim()));
    }
    if let Some(ref fp) = filter.file_path
        && !fp.trim().is_empty()
    {
        cmd.arg("--").arg(fp.trim());
    }

    let Ok(output) = cmd.current_dir(repo_root).output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_commit_log_records(&stdout)
}

fn parse_commit_log_records(raw: &str) -> Vec<CommitInfo> {
    let mut commits = Vec::new();
    for record in raw.split(RECORD_SEP) {
        let trimmed = record.trim();
        if trimmed.is_empty() {
            continue;
        }
        // If previous commit's shortstat leaked into the start of this record, split on last newline or first field.
        let parts: Vec<&str> = trimmed.split(FIELD_SEP).collect();
        if parts.len() < 8 {
            continue;
        }
        let sha_part = parts[0].lines().last().unwrap_or(parts[0]).trim();
        if sha_part.len() < 7 {
            continue;
        }
        let short_sha = parts[1].trim().to_string();
        let parents: Vec<String> = parts[2]
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        let author = parts[3].trim().to_string();
        let author_email = parts[4].trim().to_string();
        let timestamp: i64 = parts[5].trim().parse().unwrap_or(0);
        let summary = parts[6].trim().to_string();
        let dec_raw = parts[7].lines().next().unwrap_or("").trim();
        let decorations: Vec<String> = if dec_raw.is_empty() {
            Vec::new()
        } else {
            dec_raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        };

        // Shortstat may appear in trailing lines of parts[7] or next record prefix; parse if present.
        let (files_changed, additions, deletions) =
            parse_shortstat(parts[7].split_once('\n').map(|(_, s)| s).unwrap_or(""));

        commits.push(CommitInfo {
            sha: sha_part.to_string(),
            short_sha,
            parents,
            author,
            author_email,
            timestamp,
            summary,
            decorations,
            files_changed,
            additions,
            deletions,
        });
    }
    commits
}

fn parse_shortstat(stat_str: &str) -> (usize, usize, usize) {
    let mut files = 0usize;
    let mut adds = 0usize;
    let mut dels = 0usize;
    for part in stat_str.split(',') {
        let p = part.trim();
        let num = p
            .split_whitespace()
            .next()
            .and_then(|n| n.parse::<usize>().ok())
            .unwrap_or(0);
        if p.contains("file") {
            files = num;
        } else if p.contains("insertion") {
            adds = num;
        } else if p.contains("deletion") {
            dels = num;
        }
    }
    (files, adds, dels)
}

// INFO: Assigns branch lanes to commits for rendering a compact interactive commit graph.
pub fn compute_commit_graph(commits: &[CommitInfo], head_sha: Option<&str>) -> Vec<GraphRow> {
    let mut rows = Vec::with_capacity(commits.len());
    let mut active_lanes: Vec<Option<String>> = Vec::new();

    for commit in commits {
        // Find existing lane expecting this commit SHA, or allocate a new lane.
        let lane = if let Some(idx) = active_lanes
            .iter()
            .position(|slot| slot.as_deref() == Some(commit.sha.as_str()))
        {
            idx
        } else if let Some(empty_idx) = active_lanes.iter().position(|slot| slot.is_none()) {
            active_lanes[empty_idx] = Some(commit.sha.clone());
            empty_idx
        } else {
            active_lanes.push(Some(commit.sha.clone()));
            active_lanes.len() - 1
        };

        // Clear any duplicate slots pointing to this commit (merge convergence).
        for (i, slot) in active_lanes.iter_mut().enumerate() {
            if i != lane && slot.as_deref() == Some(commit.sha.as_str()) {
                *slot = None;
            }
        }

        // Collect passing lanes before updating for parents.
        let passing_lanes: Vec<usize> = active_lanes
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                if i != lane && slot.is_some() {
                    Some(i)
                } else {
                    None
                }
            })
            .collect();

        // Update lane state with commit's parents.
        let mut parent_lanes = Vec::with_capacity(commit.parents.len());
        if let Some(first_parent) = commit.parents.first() {
            active_lanes[lane] = Some(first_parent.clone());
            parent_lanes.push(lane);
            for p in commit.parents.iter().skip(1) {
                if let Some(existing) = active_lanes
                    .iter()
                    .position(|slot| slot.as_deref() == Some(p.as_str()))
                {
                    parent_lanes.push(existing);
                } else if let Some(empty_idx) = active_lanes.iter().position(|slot| slot.is_none())
                {
                    active_lanes[empty_idx] = Some(p.clone());
                    parent_lanes.push(empty_idx);
                } else {
                    active_lanes.push(Some(p.clone()));
                    parent_lanes.push(active_lanes.len() - 1);
                }
            }
        } else {
            active_lanes[lane] = None;
        }

        // Trim trailing empty lanes.
        while active_lanes.last().is_some_and(|s| s.is_none()) {
            active_lanes.pop();
        }

        let max_lanes = active_lanes.len().max(lane + 1);
        let is_head = head_sha.is_some_and(|h| h == commit.sha)
            || commit.decorations.iter().any(|d| d.contains("HEAD"));

        rows.push(GraphRow {
            commit: commit.clone(),
            lane,
            max_lanes,
            parent_lanes,
            passing_lanes,
            is_head,
        });
    }

    rows
}

// INFO: Loads full commit details, changed file list, and unified diff for a commit SHA.
pub fn load_commit_detail(repo_root: impl AsRef<Path>, sha: &str) -> Option<CommitDetail> {
    let repo_root = repo_root.as_ref();
    let format_arg = format!(
        "--format=%H{f}%h{f}%P{f}%an{f}%ae{f}%cn{f}%at{f}%s{f}%b",
        f = FIELD_SEP
    );
    let meta_out = Command::new("git")
        .arg("show")
        .arg("--no-patch")
        .arg(&format_arg)
        .arg(sha)
        .current_dir(repo_root)
        .output()
        .ok()?;
    if !meta_out.status.success() {
        return None;
    }
    let meta_str = String::from_utf8_lossy(&meta_out.stdout);
    let parts: Vec<&str> = meta_str.split(FIELD_SEP).collect();
    if parts.len() < 9 {
        return None;
    }

    let mut changed_files = Vec::new();
    if let Ok(numstat) = Command::new("git")
        .arg("show")
        .arg("--numstat")
        .arg("--format=")
        .arg(sha)
        .current_dir(repo_root)
        .output()
        && numstat.status.success()
    {
        for line in String::from_utf8_lossy(&numstat.stdout).lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() >= 3 {
                let additions = cols[0].parse().unwrap_or(0);
                let deletions = cols[1].parse().unwrap_or(0);
                changed_files.push(CommitChangedFile {
                    path: cols[2].to_string(),
                    status: "M".to_string(),
                    additions,
                    deletions,
                });
            }
        }
    }

    let diff_out = Command::new("git")
        .arg("show")
        .arg("--format=")
        .arg("--unified=3")
        .arg(sha)
        .current_dir(repo_root)
        .output()
        .ok();
    let files: Vec<FileDiff> = diff_out
        .filter(|o| o.status.success())
        .map(|o| parse_unified_diff(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();
    let files_changed = files.len();
    let total_additions = files.iter().map(|f| f.additions).sum();
    let total_deletions = files.iter().map(|f| f.deletions).sum();

    Some(CommitDetail {
        sha: parts[0].trim().to_string(),
        short_sha: parts[1].trim().to_string(),
        parents: parts[2]
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect(),
        author: parts[3].trim().to_string(),
        author_email: parts[4].trim().to_string(),
        committer: parts[5].trim().to_string(),
        timestamp: parts[6].trim().parse().unwrap_or(0),
        subject: parts[7].trim().to_string(),
        body: parts[8].trim().to_string(),
        changed_files,
        diff: RepoDiff {
            files,
            total_additions,
            total_deletions,
            files_changed,
        },
    })
}

// INFO: Loads chronological file history following renames (`git log --follow`).
pub fn load_file_history(
    repo_root: impl AsRef<Path>,
    file_path: impl AsRef<Path>,
    limit: usize,
) -> Vec<FileRevision> {
    let repo_root = repo_root.as_ref();
    let file_path = file_path.as_ref();
    let rel = file_path.strip_prefix(repo_root).unwrap_or(file_path);
    let limit = if limit == 0 { 100 } else { limit };

    let format_arg = format!(
        "--format=%H{f}%h{f}%an{f}%at{f}%s{r}",
        f = FIELD_SEP,
        r = RECORD_SEP
    );
    let Ok(output) = Command::new("git")
        .arg("log")
        .arg("--follow")
        .arg(&format_arg)
        .arg(format!("--max-count={}", limit))
        .arg("--")
        .arg(rel)
        .current_dir(repo_root)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut revs = Vec::new();
    for rec in String::from_utf8_lossy(&output.stdout).split(RECORD_SEP) {
        let trimmed = rec.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split(FIELD_SEP).collect();
        if parts.len() < 5 {
            continue;
        }
        revs.push(FileRevision {
            sha: parts[0].trim().to_string(),
            short_sha: parts[1].trim().to_string(),
            author: parts[2].trim().to_string(),
            timestamp: parts[3].trim().parse().unwrap_or(0),
            summary: parts[4].trim().to_string(),
            path: rel.to_string_lossy().to_string(),
            additions: 0,
            deletions: 0,
        });
    }
    revs
}

// INFO: Loads revision history for a specific 1-based line range (`git log -L start,end:file`).
pub fn load_line_history(
    repo_root: impl AsRef<Path>,
    file_path: impl AsRef<Path>,
    start_line: usize,
    end_line: usize,
    limit: usize,
) -> Vec<LineRevision> {
    let repo_root = repo_root.as_ref();
    let file_path = file_path.as_ref();
    let rel = file_path.strip_prefix(repo_root).unwrap_or(file_path);
    let limit = if limit == 0 { 50 } else { limit };
    let range_arg = format!(
        "{},{}:{}",
        start_line.max(1),
        end_line.max(1),
        rel.display()
    );
    let format_arg = format!(
        "--format={r}%H{f}%h{f}%an{f}%at{f}%s",
        f = FIELD_SEP,
        r = RECORD_SEP
    );

    let Ok(output) = Command::new("git")
        .arg("log")
        .arg(format!("--max-count={}", limit))
        .arg(&format_arg)
        .arg("-L")
        .arg(&range_arg)
        .current_dir(repo_root)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut revs = Vec::new();
    for rec in String::from_utf8_lossy(&output.stdout).split(RECORD_SEP) {
        let trimmed = rec.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut lines = trimmed.lines();
        let Some(header) = lines.next() else {
            continue;
        };
        let parts: Vec<&str> = header.split(FIELD_SEP).collect();
        if parts.len() < 5 {
            continue;
        }
        revs.push(LineRevision {
            sha: parts[0].trim().to_string(),
            short_sha: parts[1].trim().to_string(),
            author: parts[2].trim().to_string(),
            timestamp: parts[3].trim().parse().unwrap_or(0),
            summary: parts[4].trim().to_string(),
            patch_lines: lines.map(ToString::to_string).collect(),
        });
    }
    revs
}

// INFO: Aggregates contributor commit counts and latest activity timestamps from `git log`.
pub fn load_contributors(repo_root: impl AsRef<Path>, limit: usize) -> Vec<ContributorInfo> {
    let repo_root = repo_root.as_ref();
    let max_commits = if limit == 0 { 2000 } else { limit };
    let format_arg = format!("--format=%an{f}%ae{f}%at", f = FIELD_SEP);
    let Ok(output) = Command::new("git")
        .arg("log")
        .arg(format!("--max-count={}", max_commits))
        .arg(&format_arg)
        .current_dir(repo_root)
        .output()
    else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let mut map: HashMap<String, ContributorInfo> = HashMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let parts: Vec<&str> = line.split(FIELD_SEP).collect();
        if parts.len() < 3 {
            continue;
        }
        let name = parts[0].trim().to_string();
        let email = parts[1].trim().to_string();
        let ts: i64 = parts[2].trim().parse().unwrap_or(0);
        if name.is_empty() {
            continue;
        }
        let key = if email.is_empty() {
            name.clone()
        } else {
            email.clone()
        };
        let entry = map.entry(key).or_insert_with(|| ContributorInfo {
            name,
            email,
            commit_count: 0,
            last_timestamp: 0,
        });
        entry.commit_count += 1;
        if ts > entry.last_timestamp {
            entry.last_timestamp = ts;
        }
    }

    let mut list: Vec<ContributorInfo> = map.into_values().collect();
    list.sort_by(|a, b| {
        b.commit_count
            .cmp(&a.commit_count)
            .then_with(|| b.last_timestamp.cmp(&a.last_timestamp))
    });
    list
}

// INFO: Computes a `RepoDiff` comparing two Git revisions (`rev_a`..`rev_b` or working tree when `rev_b` is None).
pub fn load_revision_diff(
    repo_root: impl AsRef<Path>,
    rev_a: &str,
    rev_b: Option<&str>,
) -> RepoDiff {
    let repo_root = repo_root.as_ref();
    let mut cmd = Command::new("git");
    cmd.arg("diff").arg("--unified=3").arg(rev_a);
    if let Some(b) = rev_b {
        cmd.arg(b);
    }
    let Ok(output) = cmd.current_dir(repo_root).output() else {
        return RepoDiff::default();
    };
    if !output.status.success() {
        return RepoDiff::default();
    }
    let files = parse_unified_diff(&String::from_utf8_lossy(&output.stdout));
    let files_changed = files.len();
    let total_additions = files.iter().map(|f| f.additions).sum();
    let total_deletions = files.iter().map(|f| f.deletions).sum();
    RepoDiff {
        files,
        total_additions,
        total_deletions,
        files_changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_commit_graph_assigns_lanes_and_head() {
        let commits = vec![
            CommitInfo {
                sha: "c3".into(),
                short_sha: "c3".into(),
                parents: vec!["c2".into(), "b1".into()],
                author: "Alice".into(),
                author_email: "a@x.com".into(),
                timestamp: 300,
                summary: "Merge branch".into(),
                decorations: vec!["HEAD -> main".into()],
                files_changed: 2,
                additions: 5,
                deletions: 1,
            },
            CommitInfo {
                sha: "b1".into(),
                short_sha: "b1".into(),
                parents: vec!["c1".into()],
                author: "Bob".into(),
                author_email: "b@x.com".into(),
                timestamp: 250,
                summary: "Feature".into(),
                decorations: vec!["feat".into()],
                files_changed: 1,
                additions: 3,
                deletions: 0,
            },
            CommitInfo {
                sha: "c2".into(),
                short_sha: "c2".into(),
                parents: vec!["c1".into()],
                author: "Alice".into(),
                author_email: "a@x.com".into(),
                timestamp: 200,
                summary: "Main work".into(),
                decorations: vec![],
                files_changed: 1,
                additions: 1,
                deletions: 0,
            },
            CommitInfo {
                sha: "c1".into(),
                short_sha: "c1".into(),
                parents: vec![],
                author: "Alice".into(),
                author_email: "a@x.com".into(),
                timestamp: 100,
                summary: "Init".into(),
                decorations: vec![],
                files_changed: 1,
                additions: 10,
                deletions: 0,
            },
        ];

        let graph = compute_commit_graph(&commits, Some("c3"));
        assert_eq!(graph.len(), 4);
        assert!(graph[0].is_head);
        assert_eq!(graph[0].lane, 0);
        assert_eq!(graph[0].parent_lanes, vec![0, 1]);
        assert_eq!(graph[1].lane, 1);
    }
}
