/// Get the repo folder name (last component of --show-toplevel).
pub fn git_repo_name(dir: &str) -> Option<String> {
    std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--show-toplevel"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            let toplevel = String::from_utf8_lossy(&o.stdout).trim().to_string();
            std::path::Path::new(&toplevel)
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
        })
}

/// Detect if `dir` is a linked worktree. Returns the worktree folder name if so, None if main.
pub fn git_worktree_name(dir: &str) -> Option<String> {
    let toplevel = std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--show-toplevel"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())?;

    let common_dir = std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--git-common-dir"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())?;

    // Resolve common_dir relative to toplevel/.git if needed
    let common_path = if std::path::Path::new(&common_dir).is_absolute() {
        std::path::PathBuf::from(&common_dir)
    } else {
        std::path::Path::new(&toplevel).join(".git").join(&common_dir)
    };
    let common_resolved = common_path.canonicalize().ok()?;

    let git_dir = std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--git-dir"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())?;

    let git_path = if std::path::Path::new(&git_dir).is_absolute() {
        std::path::PathBuf::from(&git_dir)
    } else {
        std::path::Path::new(&toplevel).join(&git_dir)
    };
    let git_resolved = git_path.canonicalize().ok()?;

    // If git-dir != git-common-dir, this is a linked worktree
    if git_resolved != common_resolved {
        std::path::Path::new(&toplevel)
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
    } else {
        None
    }
}

/// Get the current git branch for a directory.
pub fn git_branch(dir: &str) -> Option<String> {
    std::process::Command::new("git")
        .args(["-C", dir, "rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|b| !b.is_empty())
}
