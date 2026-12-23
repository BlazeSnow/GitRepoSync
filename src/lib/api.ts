import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, LoginResult, McpConfig, OperationLog, Repo, SyncRun } from "./types";


export const api = {
  login(username: string, password: string, remember: boolean) {
    return invoke<LoginResult>("login", { username, password, remember });
  },
  restoreSession(token: string) {
    return invoke<string>("restore_session", { token });
  },
  logout(token: string) {
    return invoke<void>("logout", { token });
  },
  changePassword(token: string, oldPassword: string, newPassword: string) {
    return invoke<void>("change_password", { token, oldPassword, newPassword });
  },
  listRepos(token: string) {
    return invoke<Repo[]>("list_repos", { token });
  },
  openRepoDir(token: string, name: string) {
    return invoke<void>("open_repo_dir", { token, name });
  },
  startSync(token: string, names: string[]) {
    return invoke<number>("start_sync", { token, names });
  },
  stopSync(token: string, name?: string | null) {
    return invoke<void>("stop_sync", { token, name: name ?? null });
  },
  getAppInfo(token: string) {
    return invoke<AppInfo>("get_app_info", { token });
  },
  getMcpConfig(token: string) {
    return invoke<McpConfig>("get_mcp_config", { token });
  },
  regenerateMcpKey(token: string) {
    return invoke<string>("regenerate_mcp_api_key", { token });
  },
  getBaseDir(token: string) {
    return invoke<string>("get_base_dir", { token });
  },
  setBaseDir(token: string, baseDir: string) {
    return invoke<void>("set_base_dir", { token, baseDir });
  },
  listLogs(token: string, limit?: number) {
    return invoke<OperationLog[]>("list_operation_logs", { token, limit: limit ?? null });
  },
  listSyncRuns(token: string, name?: string, limit?: number) {
    return invoke<SyncRun[]>("list_sync_runs", { token, name: name ?? null, limit: limit ?? null });
  },
};
