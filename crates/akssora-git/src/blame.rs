use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

// INFO: Per-line Git blame attribution parsed from `git blame --porcelain`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlameLine {
    pub line_number: usize,
    pub sha: String,
    pub short_sha: String,
    pub author: String,
    pub author_email: String,
    pub timestamp: i64,
    pub committer: String,
    pub summary: String,
    pub previous_sha: Option<String>,
    pub previous_path: Option<String>,
    pub is_uncommitted: bool,
}

// INFO: Complete blame data and age bounds for a single file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileBlame {
    pub lines: Vec<BlameLine>,
    pub min_timestamp: i64,
    pub max_timestamp: i64,
    pub unique_authors: Vec<String>,
}

impl FileBlame {
    // INFO: Looks up blame metadata for a 0-based editor line index.
    pub fn line(&self, zero_based_line: usize) -> Option<&BlameLine> {
        self.lines.get(zero_based_line)
    }

    // INFO: Computes normalized recency in [0.0, 1.0] for heatmap coloring (1.0 = newest).
    pub fn heatmap_intensity(&self, zero_based_line: usize) -> f32 {
        let Some(entry) = self.lines.get(zero_based_line) else {
            return 0.0;
        };
        if entry.is_uncommitted {
            return 1.0;
        }
        let span = (self.max_timestamp - self.min_timestamp).max(1);
        ((entry.timestamp - self.min_timestamp) as f64 / span as f64).clamp(0.05, 1.0) as f32
    }

    // INFO: Returns the most recent non-uncommitted commit in the file, if any.
    pub fn latest_commit(&self) -> Option<&BlameLine> {
        self.lines
            .iter()
            .filter(|l| !l.is_uncommitted)
            .max_by_key(|l| l.timestamp)
    }
}

// INFO: Executes `git blame --porcelain` for a file and parses every line's commit metadata.
pub fn blame_file(repo_root: impl AsRef<Path>, file_path: impl AsRef<Path>) -> Option<FileBlame> {
    let repo_root = repo_root.as_ref();
    let file_path = file_path.as_ref();
    let rel = file_path.strip_prefix(repo_root).unwrap_or(file_path);

    let output = Command::new("git")
        .arg("blame")
        .arg("--porcelain")
        .arg("--")
        .arg(rel)
        .current_dir(repo_root)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Some(parse_porcelain_blame(&stdout))
}

#[derive(Clone, Debug, Default)]
struct CachedCommitMeta {
    author: String,
    author_email: String,
    timestamp: i64,
    committer: String,
    summary: String,
    previous_sha: Option<String>,
    previous_path: Option<String>,
}

// INFO: Parses `git blame --porcelain` output into structured per-line records.
pub fn parse_porcelain_blame(raw: &str) -> FileBlame {
    let mut result = FileBlame::default();
    let mut commit_cache: HashMap<String, CachedCommitMeta> = HashMap::new();
    let mut authors_seen: Vec<String> = Vec::new();

    let mut cur_sha = String::new();
    let mut cur_line_num: usize = 0;
    let mut cur_meta = CachedCommitMeta::default();
    let mut in_header = false;

    for line in raw.lines() {
        if line.starts_with('\t') {
            // Content line closes the current blame entry.
            if !cur_sha.is_empty() {
                let is_uncommitted = cur_sha.chars().all(|c| c == '0');
                let short_sha = if is_uncommitted {
                    "0000000".to_string()
                } else {
                    cur_sha.chars().take(7).collect()
                };

                let meta = commit_cache
                    .entry(cur_sha.clone())
                    .or_insert_with(|| cur_meta.clone())
                    .clone();

                if !is_uncommitted
                    && !meta.author.is_empty()
                    && !authors_seen.contains(&meta.author)
                {
                    authors_seen.push(meta.author.clone());
                }

                if !is_uncommitted && meta.timestamp > 0 {
                    if result.min_timestamp == 0 || meta.timestamp < result.min_timestamp {
                        result.min_timestamp = meta.timestamp;
                    }
                    if meta.timestamp > result.max_timestamp {
                        result.max_timestamp = meta.timestamp;
                    }
                }

                result.lines.push(BlameLine {
                    line_number: cur_line_num,
                    sha: cur_sha.clone(),
                    short_sha,
                    author: if is_uncommitted {
                        "Not Committed Yet".to_string()
                    } else {
                        meta.author
                    },
                    author_email: meta.author_email,
                    timestamp: meta.timestamp,
                    committer: meta.committer,
                    summary: if is_uncommitted {
                        "Uncommitted changes".to_string()
                    } else {
                        meta.summary
                    },
                    previous_sha: meta.previous_sha,
                    previous_path: meta.previous_path,
                    is_uncommitted,
                });
            }
            in_header = false;
            cur_meta = CachedCommitMeta::default();
            continue;
        }

        if !in_header {
            // Header line: "<40-hex-sha> <orig-line> <final-line> [<num-lines>]"
            let mut parts = line.split_whitespace();
            if let (Some(sha), Some(_orig), Some(final_ln)) =
                (parts.next(), parts.next(), parts.next())
                && sha.len() >= 40
                && sha.chars().all(|c| c.is_ascii_hexdigit())
            {
                cur_sha = sha.to_string();
                cur_line_num = final_ln.parse().unwrap_or(0);
                cur_meta = commit_cache.get(&cur_sha).cloned().unwrap_or_default();
                in_header = true;
            }
            continue;
        }

        if let Some(val) = line.strip_prefix("author ") {
            cur_meta.author = val.to_string();
        } else if let Some(val) = line.strip_prefix("author-mail ") {
            cur_meta.author_email = val.trim_matches(|c| c == '<' || c == '>').to_string();
        } else if let Some(val) = line.strip_prefix("author-time ") {
            cur_meta.timestamp = val.trim().parse().unwrap_or(0);
        } else if let Some(val) = line.strip_prefix("committer ") {
            cur_meta.committer = val.to_string();
        } else if let Some(val) = line.strip_prefix("summary ") {
            cur_meta.summary = val.to_string();
        } else if let Some(val) = line.strip_prefix("previous ")
            && let Some((prev_sha, prev_path)) = val.split_once(' ')
        {
            cur_meta.previous_sha = Some(prev_sha.to_string());
            cur_meta.previous_path = Some(prev_path.to_string());
        }

        if let Some(cached) = commit_cache.get_mut(&cur_sha) {
            *cached = cur_meta.clone();
        }
    }

    result.unique_authors = authors_seen;
    result
}

// INFO: Formats a Unix timestamp as a concise relative age string (e.g. "3d ago", "2mo ago").
pub fn format_relative_time(timestamp: i64) -> String {
    if timestamp <= 0 {
        return "just now".to_string();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(timestamp);
    let diff = (now - timestamp).max(0);
    if diff < 60 {
        "just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else if diff < 86_400 * 30 {
        format!("{}d ago", diff / 86_400)
    } else if diff < 86_400 * 365 {
        format!("{}mo ago", diff / (86_400 * 30))
    } else {
        format!("{}y ago", diff / (86_400 * 365))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_porcelain_blame_and_heatmap() {
        let sample = "\
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa 1 1 1
author Alice
author-mail <alice@example.com>
author-time 1700000000
committer Alice
summary Initial commit
filename src/main.rs
\tfn main() {}
0000000000000000000000000000000000000000 2 2 1
author Not Committed Yet
author-time 1700001000
summary Not Committed Yet
filename src/main.rs
\tprintln!(\"hi\");
";
        let blame = parse_porcelain_blame(sample);
        assert_eq!(blame.lines.len(), 2);
        assert_eq!(blame.lines[0].author, "Alice");
        assert_eq!(blame.lines[0].short_sha, "aaaaaaa");
        assert!(!blame.lines[0].is_uncommitted);
        assert!(blame.lines[1].is_uncommitted);
        assert_eq!(blame.unique_authors, vec!["Alice".to_string()]);
        assert_eq!(blame.heatmap_intensity(1), 1.0);
    }
}
