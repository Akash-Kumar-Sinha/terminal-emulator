pub mod blame;
pub mod branch;
pub mod diff;
pub mod history;
pub mod indexed_diff;
pub mod refs;
pub mod repo_diff;
pub mod status;

pub use blame::{BlameLine, FileBlame, blame_file, format_relative_time, parse_porcelain_blame};
pub use branch::GitInspector;
pub use diff::{
    EditOp, GIT_DELETED_COLOR, LineGitChange, LineGitStatus, compute_line_diff, myers_diff,
};
pub use history::{
    CommitChangedFile, CommitDetail, CommitInfo, CommitSearchFilter, ContributorInfo, FileRevision,
    GraphRow, LineRevision, compute_commit_graph, load_commit_detail, load_commit_history,
    load_contributors, load_file_history, load_line_history, load_revision_diff,
};
pub use indexed_diff::{IndexedFileDiff, IndexedHunk, IndexedRepoDiff};
pub use refs::{
    BranchInfo, RemoteInfo, RemoteProvider, RepoOverview, StashInfo, TagInfo, WorktreeInfo,
    add_remote, add_worktree, cherry_pick, create_branch, create_tag, delete_branch, delete_tag,
    fetch_remote, list_branches_detailed, list_remotes, list_stashes, list_tags, list_worktrees,
    load_repo_overview, merge_branch, prune_remote, pull_remote, rebase_branch,
    redact_url_credentials, remove_remote, remove_worktree, rename_branch, revert_commit,
    stash_apply, stash_drop, stash_pop, stash_save,
};
pub use repo_diff::{
    DiffHunk, DiffLine, DiffLineType, FileDiff, RepoDiff, load_repo_diff, load_repo_diff_indexed,
    parse_unified_diff,
};
pub use status::{FileGitStatus, GitFileChange, GitRepoStatus};
