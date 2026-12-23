# Git Repo Sync backend messages (English).
# Keys mirror locales/zh-CN/main.ftl; missing keys fall back to zh-CN.

# ---------- Auth ----------
invalid-credentials = Incorrect username or password
login-failed-log = Sign-in failed: incorrect username or password
session-expired = Session expired; please sign in again
new-password-too-short = New password must be at least 6 characters
user-not-found = User not found
wrong-password = Current password is incorrect
log-login = Signed in
log-logout = Signed out
log-change-password = Changed password

# ---------- Repositories ----------
repo-not-found = Repository not found
repo-dir-not-exist = Local directory does not exist (the repository may not be cloned yet): {$dir}

# ---------- Sync ----------
log-sync-started = Started syncing repository "{$name}"
log-sync-success = Repository "{$name}" synced successfully
log-sync-failed = Repository "{$name}" failed to sync
log-sync-failed-reason = Repository "{$name}" failed to sync: {$reason}
log-sync-stopped = Repository "{$name}" sync stopped
log-sync-stopped-cmd = Stop sync
sync-no-source = Source URL (origin) is missing; cannot sync
sync-no-targets = No backup remote configured; cannot sync
step-clone = Cloned from source URL to local staging directory
step-fetch = Fetched updates from source URL
step-lfs = Fetched LFS files
step-submodule = Updated submodules
step-push = Pushed to backup remotes
push-target-failed = Push to backup remote {$remote} failed: {$err}
warn-lfs-push = ⚠ LFS object pre-upload failed: {$err}
warn-lfs-config = ⚠ Failed to write LFS locking config; skipped: {$err}
lfs-skipped = git-lfs not detected; skipped LFS file fetch
manually-stopped = Manually stopped sync
git-spawn-error = Failed to launch git command: {$err} (make sure Git is installed and added to PATH)
git-timeout = git command timed out ({$secs} s)
warn-submodule = ⚠ Submodule update failed; skipped: {$err}
warn-lfs-fetch = ⚠ LFS file fetch failed; LFS content in this backup may be incomplete: {$err}
git-wait-error = Failed to wait for git child process to exit
process-terminated = git child process was terminated

# ---------- Settings ----------
base-dir-empty = Local repositories directory must not be empty
log-base-dir-changed = Changed local repositories directory to {$dir}
log-mcp-key-regenerated = Regenerated MCP API Key

# ---------- MCP ----------
mcp-unauthorized = unauthorized: invalid API Key
mcp-method-not-found = method not found: {$method}
mcp-unknown-tool = unknown tool: {$tool}
mcp-internal-error = Internal error while handling the request
log-mcp-sync = Triggered sync via MCP
log-mcp-sync-batch = Triggered batch sync of {$count} repositories via MCP
sync-repos-no-selector = Provide either names (repository name list) or days (sync range in days)
sync-names-empty = names (repository name list) must not be empty
log-mcp-base-dir-changed = Changed local repositories directory to {$dir} via MCP

# ---------- MCP tool descriptions ----------
tool-list-repos = List all Git repositories under the local repositories directory (scanned live) with their latest sync status
tool-sync-repo = Start syncing the specified repository immediately (async; use get_sync_status to check progress)
tool-sync-repo-name = Repository name (subdirectory name under the local repositories directory)
tool-sync-repos = Trigger batch syncs: provide names to sync a list of repository names, or days for a range (0 = all repositories, N = not synced in the last N days including never synced, matching the app's filter). Repositories without a backup remote are skipped; names takes precedence when both are given. Async; use get_sync_status to check progress
tool-sync-repos-names = Repository name list (optional; use either this or days)
tool-sync-repos-days = Sync range in days (optional; 0 = all repositories, N = not synced in the last N days including never synced)
tool-stop-syncs = Stop syncing: terminate queued and running sync jobs (works across processes)
tool-stop-syncs-names = Repository names to stop syncing (optional; defaults to all active jobs)
tool-get-sync-status = Query the latest sync status of all repositories
tool-list-logs = List operation logs newest first (action, operator, time)
tool-list-logs-limit = Maximum number of entries to return (optional, default 200, max 1000)
tool-list-sync-runs = Query sync run history (status, start and finish times, operator and full failure reason per run, newest first)
tool-list-sync-runs-name = Repository name (optional; queries all repositories when omitted)
tool-list-sync-runs-limit = Maximum number of entries to return (optional, default 50, max 500)
tool-get-base-dir = Query the local repositories directory (parent directory of local staging repositories)
tool-set-base-dir = Change the local repositories directory (parent directory of local staging repositories)
tool-set-base-dir-base-dir = Full path of the local repositories directory
