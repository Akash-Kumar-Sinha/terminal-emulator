use std::fs;
use std::path::Path;
use std::process::Command;

use akssora_git::{
    CommitSearchFilter, RemoteProvider, blame_file, compute_commit_graph, create_branch,
    create_tag, list_branches_detailed, list_stashes, list_tags, list_worktrees,
    load_commit_detail, load_commit_history, load_contributors, load_file_history,
    load_line_history, load_repo_overview, load_revision_diff, merge_branch, stash_pop, stash_save,
};

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git command failed to spawn");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn test_full_git_intelligence_pipeline_on_real_repo() {
    let tmp = std::env::temp_dir().join(format!("akssora_git_intel_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    git(&tmp, &["init", "-b", "main"]);
    git(&tmp, &["config", "user.name", "Alice"]);
    git(&tmp, &["config", "user.email", "alice@example.com"]);

    // Commit 1
    let file_a = tmp.join("alpha.txt");
    fs::write(&file_a, "line one\nline two\nline three\nline four\n").unwrap();
    git(&tmp, &["add", "alpha.txt"]);
    git(&tmp, &["commit", "-m", "Initial commit"]);

    // Feature branch + Commit 2 by Bob
    create_branch(&tmp, "feat/rename", None).unwrap();
    git(&tmp, &["config", "user.name", "Bob"]);
    git(&tmp, &["config", "user.email", "bob@example.com"]);
    git(&tmp, &["mv", "alpha.txt", "beta.txt"]);
    let file_b = tmp.join("beta.txt");
    fs::write(
        &file_b,
        "line one\nline two updated\nline three\nline four\nline five\n",
    )
    .unwrap();
    git(&tmp, &["add", "beta.txt"]);
    git(
        &tmp,
        &["commit", "-m", "Rename alpha to beta and update line 2"],
    );

    // Switch back to main and merge
    git(&tmp, &["checkout", "main"]);
    merge_branch(&tmp, "feat/rename").unwrap();

    // Annotated tag
    create_tag(&tmp, "v1.0.0", None, Some("Release 1.0")).unwrap();

    // Uncommitted change + stash
    fs::write(
        &file_b,
        "line one\nline two updated\nline three\nline four\nline five\nstash line\n",
    )
    .unwrap();
    stash_save(&tmp, Some("wip stash"), false).unwrap();
    let stashes = list_stashes(&tmp);
    assert_eq!(stashes.len(), 1);
    assert!(stashes[0].message.contains("wip stash"));
    stash_pop(&tmp, "stash@{0}").unwrap();

    // 1. Overview
    let overview = load_repo_overview(&tmp).expect("overview");
    assert_eq!(overview.branch, "main");
    assert!(!overview.is_detached);
    assert_eq!(overview.unstaged_count, 1);

    // 2. Branches & Tags & Worktrees
    let branches = list_branches_detailed(&tmp);
    assert!(branches.iter().any(|b| b.name == "main" && b.is_current));
    assert!(branches.iter().any(|b| b.name == "feat/rename"));

    let tags = list_tags(&tmp);
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].name, "v1.0.0");
    assert!(tags[0].is_annotated);

    let worktrees = list_worktrees(&tmp);
    assert_eq!(worktrees.len(), 1);
    assert!(worktrees[0].is_main);

    // 3. Blame & Heatmap
    let blame = blame_file(&tmp, &file_b).expect("blame");
    assert_eq!(blame.lines.len(), 6);
    assert_eq!(blame.lines[0].author, "Alice");
    assert_eq!(blame.lines[1].author, "Bob");
    assert!(blame.lines[5].is_uncommitted);
    assert_eq!(blame.heatmap_intensity(5), 1.0);

    // 4. Commit History & Graph
    let commits = load_commit_history(&tmp, &CommitSearchFilter::default());
    assert!(commits.len() >= 2);
    let graph = compute_commit_graph(&commits, Some(&commits[0].sha));
    assert!(graph[0].is_head);

    // 5. Commit Detail
    let detail = load_commit_detail(&tmp, &commits[0].sha).expect("commit detail");
    assert!(!detail.changed_files.is_empty());

    // 6. File History (follows rename from alpha.txt -> beta.txt)
    let fhist = load_file_history(&tmp, &file_b, 20);
    assert_eq!(fhist.len(), 2);

    // 7. Line History
    let lhist = load_line_history(&tmp, &file_b, 2, 2, 10);
    assert!(!lhist.is_empty());

    // 8. Contributors
    let contribs = load_contributors(&tmp, 100);
    assert_eq!(contribs.len(), 2);

    // 9. Revision diff
    let rdiff = load_revision_diff(&tmp, "HEAD~1", Some("HEAD"));
    assert!(!rdiff.files.is_empty());

    // 10. Remote provider
    let (prov, base) =
        RemoteProvider::parse_remote_url("https://token@gitlab.com/org/proj.git").unwrap();
    assert_eq!(prov, RemoteProvider::GitLab);
    assert_eq!(base, "https://gitlab.com/org/proj");

    let _ = fs::remove_dir_all(&tmp);
}
