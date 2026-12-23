//! MCP 工具层：tools/list 的工具清单（名称为协议契约，描述按会话语言返回）
//! 与 tools/call 的分发实现。仓库列表走 crate::scan 的实时扫描，
//! 日志读写直接走 AppState 的 SQLite，同步触发复用 crate::sync 的队列。

use crate::lang::{tr, tr_a, Lang};
use crate::scan;
use crate::state::{lock, normalize_base_dir, AppState, OperationLog};
use crate::sync;
use rusqlite::params;
use serde_json::{json, Value};
use std::sync::Arc;

const OPERATOR: &str = "mcp";

/// 工具描述按会话语言返回；工具名称为协议契约，不翻译
pub(super) fn tools_list(lang: Lang) -> Value {
    json!({
        "tools": [
            {
                "name": "list_repos",
                "description": tr(lang, "tool-list-repos"),
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "sync_repo",
                "description": tr(lang, "tool-sync-repo"),
                "inputSchema": {
                    "type": "object",
                    "properties": { "name": { "type": "string", "description": tr(lang, "tool-sync-repo-name") } },
                    "required": ["name"]
                }
            },
            {
                "name": "sync_repos",
                "description": tr(lang, "tool-sync-repos"),
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "names": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": tr(lang, "tool-sync-repos-names")
                        },
                        "days": {
                            "type": "integer",
                            "description": tr(lang, "tool-sync-repos-days")
                        }
                    }
                }
            },
            {
                "name": "stop_syncs",
                "description": tr(lang, "tool-stop-syncs"),
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "names": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": tr(lang, "tool-stop-syncs-names")
                        }
                    }
                }
            },
            {
                "name": "get_sync_status",
                "description": tr(lang, "tool-get-sync-status"),
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "list_logs",
                "description": tr(lang, "tool-list-logs"),
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "limit": { "type": "integer", "description": tr(lang, "tool-list-logs-limit") }
                    }
                }
            },
            {
                "name": "list_sync_runs",
                "description": tr(lang, "tool-list-sync-runs"),
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": tr(lang, "tool-list-sync-runs-name") },
                        "limit": { "type": "integer", "description": tr(lang, "tool-list-sync-runs-limit") }
                    }
                }
            },
            {
                "name": "get_base_dir",
                "description": tr(lang, "tool-get-base-dir"),
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "set_base_dir",
                "description": tr(lang, "tool-set-base-dir"),
                "inputSchema": {
                    "type": "object",
                    "properties": { "base_dir": { "type": "string", "description": tr(lang, "tool-set-base-dir-base-dir") } },
                    "required": ["base_dir"]
                }
            }
        ]
    })
}

/// 仓库列表：实时扫描基地址得到的真实列表（物理目录在就在）
fn list_repos_value(state: &AppState) -> Result<Value, String> {
    serde_json::to_value(scan::list_repos(state)).map_err(|e| e.to_string())
}

/// 按时间倒序列出操作日志（limit 已由调用方钳制）
fn list_logs_value(state: &AppState, limit: i64) -> Result<Value, String> {
    let conn = lock(&state.conn);
    let mut stmt = conn
        .prepare(
            "SELECT id, action, operator, created_at FROM operation_logs
             ORDER BY id DESC LIMIT ?1",
        )
        .map_err(|e| e.to_string())?;
    let logs = stmt
        .query_map(params![limit], |row| {
            Ok(OperationLog {
                id: row.get(0)?,
                action: row.get(1)?,
                operator: row.get(2)?,
                created_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    serde_json::to_value(logs).map_err(|e| e.to_string())
}

pub(super) fn tools_call(
    state: &Arc<AppState>,
    lang: Lang,
    params: &Value,
) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let args = params.get("arguments").cloned().unwrap_or(json!({}));

    let result: Result<Value, String> = match name {
        "list_repos" | "get_sync_status" => list_repos_value(state),
        "list_logs" => {
            // 只读操作不写日志（与 list_repos 一致），避免读取行为自我刷屏
            let limit = args
                .get("limit")
                .and_then(|v| v.as_i64())
                .unwrap_or(200)
                .clamp(1, 1000);
            list_logs_value(state, limit)
        }
        "list_sync_runs" => {
            // 只读操作不写日志（与 list_logs 一致）
            let limit = args
                .get("limit")
                .and_then(|v| v.as_i64())
                .unwrap_or(50)
                .clamp(1, 500);
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty());
            state
                .query_sync_runs(name, limit)
                .map_err(|e| e.to_string())
                .and_then(|runs| serde_json::to_value(runs).map_err(|e| e.to_string()))
        }
        "sync_repo" => {
            let repo_name = args
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            // 配置实时扫描：仓库不存在（物理目录已消失）时直接拒绝
            let base_dir = state
                .get_setting("base_dir")
                .unwrap_or_else(crate::state::default_base_dir);
            let Some(scanned) = scan::scan_one(std::path::Path::new(&base_dir), &repo_name) else {
                return Err((-32602, tr(lang, "repo-not-found")));
            };
            if scanned.source.is_empty() {
                return Err((-32602, tr(lang, "sync-no-source")));
            }
            if scanned.targets.is_empty() {
                return Err((-32602, tr(lang, "sync-no-targets")));
            }
            let results =
                sync::enqueue_syncs(state, std::slice::from_ref(&repo_name), OPERATOR, lang);
            let started = results.first().map(|(_, s)| *s).unwrap_or(false);
            state.add_log(&tr(lang, "log-mcp-sync"), OPERATOR);
            Ok(json!({ "started": started }))
        }
        "sync_repos" => {
            // 选择器二选一：names 显式列表优先；否则 days 范围（0=全部，N=最近 N 天未同步，
            // 与界面范围下拉语义一致）。两者皆缺拒绝，避免误触发全量同步
            let names_opt: Option<Vec<String>> =
                args.get("names").and_then(|v| v.as_array()).map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                });
            let days_opt = args.get("days").and_then(|v| v.as_i64());
            let names = match (names_opt, days_opt) {
                (Some(names), _) if !names.is_empty() => names,
                (Some(_), None) => {
                    return Err((-32602, tr(lang, "sync-names-empty")));
                }
                (_, Some(days)) => sync::select_stale_names(state, days),
                (None, None) => {
                    return Err((-32602, tr(lang, "sync-repos-no-selector")));
                }
            };
            // 未配置 / 已在同步的仓库报告未启动；真实同步由执行者串行消费
            let results = sync::enqueue_syncs(state, &names, OPERATOR, lang);
            let started = results.iter().filter(|(_, s)| *s).count();
            if started > 0 {
                state.add_log(
                    &tr_a(
                        lang,
                        "log-mcp-sync-batch",
                        &[("count", &started.to_string())],
                    ),
                    OPERATOR,
                );
            }
            Ok(json!({
                "requested": names.len(),
                "started": started,
                "results": results
                    .iter()
                    .map(|(name, s)| json!({ "name": name, "started": s }))
                    .collect::<Vec<_>>(),
            }))
        }
        "stop_syncs" => {
            let names_opt: Option<Vec<String>> =
                args.get("names").and_then(|v| v.as_array()).map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                });
            let (dequeued, flagged) = sync::stop_jobs(state, names_opt.as_deref());
            if !dequeued.is_empty() || !flagged.is_empty() {
                state.add_log(&tr(lang, "log-sync-stopped-cmd"), OPERATOR);
            }
            Ok(json!({
                "dequeued": dequeued,
                "stopRequested": flagged,
            }))
        }
        "get_base_dir" => Ok(json!({ "base_dir": state
            .get_setting("base_dir")
            .unwrap_or_else(crate::state::default_base_dir) })),
        "set_base_dir" => {
            let base_dir = args
                .get("base_dir")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if base_dir.is_empty() {
                return Err((-32602, tr(lang, "base-dir-empty")));
            }
            let base_dir = normalize_base_dir(&base_dir);
            state.set_setting("base_dir", &base_dir);
            state.add_log(
                &tr_a(lang, "log-mcp-base-dir-changed", &[("dir", &base_dir)]),
                OPERATOR,
            );
            Ok(json!({ "base_dir": base_dir }))
        }
        _ => return Err((-32602, tr_a(lang, "mcp-unknown-tool", &[("tool", name)]))),
    };

    match result {
        Ok(v) => Ok(json!({
            "content": [ { "type": "text", "text": serde_json::to_string_pretty(&v).unwrap_or_default() } ],
            "isError": false
        })),
        Err(e) => Ok(json!({
            "content": [ { "type": "text", "text": e } ],
            "isError": true
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    use crate::state::AppState;
    use uuid::Uuid;

    fn open_state() -> (Arc<AppState>, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("grs-mcp-test-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&root).unwrap();
        (Arc::new(AppState::open(root.join("app.db")).unwrap()), root)
    }

    fn call(state: &Arc<AppState>, tool: &str, args: Value) -> Result<Value, (i64, String)> {
        // tools_call 的 Ok 是 { content: [{text}], isError } 信封：解开为原始值 / Err
        let envelope = tools_call(state, Lang::Zh, &json!({ "name": tool, "arguments": args }))?;
        let is_error = envelope["isError"].as_bool().unwrap_or(false);
        let text = envelope["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if is_error {
            return Err((-32602, text));
        }
        serde_json::from_str(&text).map_err(|e| (-32603, e.to_string()))
    }

    /// list_logs：按时间倒序返回操作日志，limit 生效（直接插入日志行：
    /// 仓库变更类 MCP 工具已只读化，不再产生日志）
    #[test]
    fn list_logs_returns_recent_entries() {
        let (state, root) = open_state();
        {
            let conn = lock(&state.conn);
            for (i, name) in ["l1", "l2"].iter().enumerate() {
                conn.execute(
                    "INSERT INTO operation_logs (action, operator, created_at) VALUES (?1, 'mcp', ?2)",
                    params![format!("添加仓库「{name}」"), i as i64],
                )
                .unwrap();
            }
        }
        let logs = call(&state, "list_logs", json!({ "limit": 1 })).unwrap();
        let arr = logs.as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["operator"], json!("mcp"));
        assert_eq!(
            arr[0]["action"],
            json!("添加仓库「l2」"),
            "倒序：最新操作在前"
        );
        let all = call(&state, "list_logs", json!({})).unwrap();
        assert!(all.as_array().unwrap().len() >= 2);
        // limit 钳制到 [1, 1000]，非法值不报错
        let clamped = call(&state, "list_logs", json!({ "limit": 0 })).unwrap();
        assert!(!clamped.as_array().unwrap().is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    /// base_dir 往返（~ 展开为完整路径）与未知工具
    #[test]
    fn mcp_base_dir_roundtrip() {
        let (state, root) = open_state();
        assert!(call(&state, "nope", json!({})).is_err(), "未知工具");
        // base_dir 往返：~ 输入展开为完整路径
        call(&state, "set_base_dir", json!({ "base_dir": "~/repo" })).unwrap();
        let got = call(&state, "get_base_dir", json!({})).unwrap();
        let home = dirs::home_dir().expect("测试环境无用户目录");
        assert_eq!(got["base_dir"], json!(home.join("repo").to_string_lossy()));
        // 空值拒绝
        assert!(call(&state, "set_base_dir", json!({ "base_dir": "  " })).is_err());
        std::fs::remove_dir_all(&root).ok();
    }

    /// list_sync_runs：按仓库过滤与倒序返回、limit 生效、只读不写操作日志
    #[test]
    fn list_sync_runs_tool_filters_and_limits() {
        let (state, root) = open_state();
        for i in 0..5 {
            state.add_sync_run(
                if i < 3 { "a" } else { "b" },
                if i % 2 == 0 { "success" } else { "failed" },
                Some(&format!("msg-{i}")),
                "tester",
                1000 + i,
                1200 + i,
            );
        }
        let runs = call(&state, "list_sync_runs", json!({ "name": "a" })).unwrap();
        assert_eq!(runs.as_array().unwrap().len(), 3);
        assert_eq!(runs[0]["message"], json!("msg-2"), "倒序返回最新一条");
        assert_eq!(runs[0]["repoName"], json!("a"));

        let all = call(&state, "list_sync_runs", json!({ "limit": 2 })).unwrap();
        assert_eq!(all.as_array().unwrap().len(), 2, "跨仓库查询时 limit 生效");

        let logs_before: i64 = {
            let conn = lock(&state.conn);
            conn.query_row("SELECT COUNT(*) FROM operation_logs", [], |r| r.get(0))
                .unwrap()
        };
        let _ = call(&state, "list_sync_runs", json!({})).unwrap();
        let logs_after: i64 = {
            let conn = lock(&state.conn);
            conn.query_row("SELECT COUNT(*) FROM operation_logs", [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(logs_before, logs_after, "只读查询不应写操作日志");
        std::fs::remove_dir_all(&root).ok();
    }

    /// 已移除的工具（add_repo / update_repo / remove_repo / update_repos）：
    /// 不再出现在工具清单中，调用时按未知工具拒绝
    #[test]
    fn removed_repo_tools_are_gone() {
        let (state, root) = open_state();
        let list = tools_list(Lang::Zh);
        let names: Vec<&str> = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(names.len(), 9, "工具清单应为 9 个");
        assert!(names.contains(&"list_sync_runs"));
        for tool in ["add_repo", "update_repo", "remove_repo", "update_repos"] {
            assert!(!names.contains(&tool), "{tool} 不应再出现在工具清单中");
            assert!(
                call(&state, tool, json!({})).is_err(),
                "{tool} 应按未知工具拒绝"
            );
        }
        std::fs::remove_dir_all(&root).ok();
    }

    /// sync_repo 只验证拒绝路径（有效路径会拉起真实 git 同步，不在单测覆盖）：
    /// 仓库不存在（物理目录缺失）/ 无源地址 / 无备份目标均拒绝且不启动同步
    #[test]
    fn mcp_sync_repo_rejects_unconfigured() {
        let (state, root) = open_state();
        let base = root.join("base");
        state.set_setting("base_dir", &base.to_string_lossy());
        // 仓库不存在（基地址下无该目录）
        assert!(
            call(&state, "sync_repo", json!({ "name": "nope" })).is_err(),
            "仓库不存在"
        );
        // 无源地址：仓库目录存在但 config 里没有 origin
        std::fs::create_dir_all(base.join("nosource/.git")).unwrap();
        std::fs::write(
            base.join("nosource/.git/config"),
            "[core]\n\tbare = false\n",
        )
        .unwrap();
        assert!(
            call(&state, "sync_repo", json!({ "name": "nosource" })).is_err(),
            "无源地址"
        );
        // 无备份目标：只有 origin
        std::fs::create_dir_all(base.join("notarget/.git")).unwrap();
        std::fs::write(
            base.join("notarget/.git/config"),
            "[remote \"origin\"]\n\turl = https://src/notarget.git\n",
        )
        .unwrap();
        assert!(
            call(&state, "sync_repo", json!({ "name": "notarget" })).is_err(),
            "无备份目标"
        );
        // 三次拒绝均未入队：任务表保持为空
        let jobs: i64 = {
            let conn = lock(&state.conn);
            conn.query_row("SELECT COUNT(*) FROM sync_jobs", [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(jobs, 0);
        std::fs::remove_dir_all(&root).ok();
    }

    /// sync_repo 端到端：经由工具层投递任务、执行者消费执行真实流水线，
    /// 目标 bare 仓库推进到源 HEAD，操作人以 mcp 记录。
    /// 前提：中转目录由用户自行克隆并配置好远端（软件不代管远端）
    #[test]
    fn mcp_sync_repo_executes_end_to_end() {
        use std::time::{Duration, Instant};

        let (state, root) = open_state();
        let base = root.join("base");
        let source = root.join("src");
        let target = root.join("target.git");
        let git = |args: &[&str], cwd: &std::path::Path| {
            let s = std::process::Command::new("git")
                .args(args)
                .env("GIT_TERMINAL_PROMPT", "0")
                .current_dir(cwd)
                .status()
                .unwrap();
            assert!(s.success(), "git {:?} 执行失败", args);
        };
        std::fs::create_dir_all(&source).unwrap();
        git(&["init", "-q", "-b", "main"], &source);
        git(&["config", "user.name", "t"], &source);
        git(&["config", "user.email", "t@t"], &source);
        std::fs::write(source.join("a.txt"), "v1").unwrap();
        git(&["add", "."], &source);
        git(&["commit", "-q", "-m", "v1"], &source);
        git(&["init", "-q", "--bare", target.to_str().unwrap()], &root);

        state.set_setting("base_dir", &base.to_string_lossy());
        // 用户自行克隆到中转目录并添加备份远端
        std::fs::create_dir_all(&base).unwrap();
        git(
            &[
                "clone",
                "-q",
                source.to_str().unwrap(),
                base.join("demo").to_str().unwrap(),
            ],
            &root,
        );
        git(
            &["remote", "add", "backup", target.to_str().unwrap()],
            &base.join("demo"),
        );

        let r = call(&state, "sync_repo", json!({ "name": "demo" })).unwrap();
        assert_eq!(r["started"], json!(true), "已配置仓库应成功投递");

        // 轮询：任务被消费、状态成功
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            let (jobs, status): (i64, String) = {
                let conn = lock(&state.conn);
                let jobs: i64 = conn
                    .query_row("SELECT COUNT(*) FROM sync_jobs", [], |r| r.get(0))
                    .unwrap_or(-1);
                let status: String = conn
                    .query_row(
                        "SELECT last_status FROM repo_state WHERE name = 'demo'",
                        [],
                        |r| r.get(0),
                    )
                    .unwrap_or_default();
                (jobs, status)
            };
            if jobs == 0 && status == "success" {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "任务未被消费或未成功: jobs={jobs} status={status}"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
        // 目标推进到源 HEAD
        let rev = |cwd: &std::path::Path, spec: &str| {
            let out = std::process::Command::new("git")
                .args(["rev-parse", spec])
                .env("GIT_TERMINAL_PROMPT", "0")
                .current_dir(cwd)
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        assert_eq!(rev(&target, "refs/heads/main"), rev(&source, "HEAD"));
        // 操作人以 mcp 记录（触发与同步结果）
        let rows: i64 = {
            let conn = lock(&state.conn);
            conn.query_row(
                "SELECT COUNT(*) FROM operation_logs WHERE operator = 'mcp'",
                [],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert!(
            rows >= 2,
            "触发与同步结果应以 mcp 为操作人入库: rows={rows}"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    /// list_repos：扫描基地址返回真实列表，重复调用幂等
    #[test]
    fn list_repos_scans_base_dir() {
        let (state, root) = open_state();
        // 基地址内放一个带 origin + backup 远端的 git 仓库（仅 .git/config，无需真实 git）
        let base = root.join("base");
        std::fs::create_dir_all(base.join("alpha/.git")).unwrap();
        std::fs::write(
            base.join("alpha/.git/config"),
            "[remote \"origin\"]\n\turl = https://github.com/u/alpha.git\n\
             [remote \"backup\"]\n\turl = https://gitlab.com/u/alpha.git\n",
        )
        .unwrap();
        state.set_setting("base_dir", &base.to_string_lossy());

        let repos = call(&state, "list_repos", json!({})).unwrap();
        let arr = repos.as_array().unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["name"], json!("alpha"));
        assert_eq!(arr[0]["source"], json!("https://github.com/u/alpha.git"));
        let targets = arr[0]["targets"].as_array().unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0]["remote"], json!("backup"));

        // 幂等：再次扫描不产生重复
        let again = call(&state, "list_repos", json!({})).unwrap();
        assert_eq!(again.as_array().unwrap().len(), 1);
        std::fs::remove_dir_all(&root).ok();
    }

    /// sync_repos：选择器校验与批量结果报告（不触发真实同步的路径）
    #[test]
    fn mcp_sync_repos_requires_selector_and_reports_results() {
        let (state, root) = open_state();
        // 隔离基地址：避免扫到真实仓库目录
        let base = root.join("base");
        std::fs::create_dir_all(&base).unwrap();
        state.set_setting("base_dir", &base.to_string_lossy());
        // 无 names 且无 days：拒绝
        assert!(call(&state, "sync_repos", json!({})).is_err());
        // 空 names 且无 days：拒绝
        assert!(call(&state, "sync_repos", json!({ "names": [] })).is_err());
        // names 列表：不存在与未配置的仓库均报告未启动
        let r = call(&state, "sync_repos", json!({ "names": ["nope"] })).unwrap();
        assert_eq!(r["requested"], json!(1));
        assert_eq!(r["started"], json!(0));
        assert_eq!(r["results"][0]["name"], json!("nope"));
        assert_eq!(r["results"][0]["started"], json!(false));
        // days 范围：当前无任何已配置仓库，不启动任何同步
        let r = call(&state, "sync_repos", json!({ "days": 0 })).unwrap();
        assert_eq!(r["requested"], json!(0));
        assert_eq!(r["started"], json!(0));
        let jobs: i64 = {
            let conn = lock(&state.conn);
            conn.query_row("SELECT COUNT(*) FROM sync_jobs", [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(jobs, 0, "未产生真实同步任务");
        std::fs::remove_dir_all(&root).ok();
    }

    /// stop_syncs：排队任务直接出队、运行中任务写停止标记（跨进程语义），
    /// 未指定 names 时作用于全部活动任务
    #[test]
    fn stop_syncs_tool_dequeues_and_flags() {
        let (state, root) = open_state();
        // 直接插入任务行（不竞选执行者，避免 worker 拉起真实同步）
        {
            let conn = lock(&state.conn);
            for (name, st) in [("r1", "running"), ("r2", "queued")] {
                conn.execute(
                    "INSERT INTO sync_jobs (repo_name, operator, lang, state, created_at)
                     VALUES (?1, 'mcp', 'zh', ?2, 0)",
                    rusqlite::params![name, st],
                )
                .unwrap();
            }
        }
        // 指定 names：仅作用于 r2（排队 → 出队）
        let r = call(&state, "stop_syncs", json!({ "names": ["r2"] })).unwrap();
        assert_eq!(r["dequeued"], json!(["r2"]));
        assert_eq!(r["stopRequested"], json!([]));
        let active = |name: &str| {
            let conn = lock(&state.conn);
            conn.query_row(
                "SELECT 1 FROM sync_jobs WHERE repo_name = ?1 AND state IN ('queued', 'running')",
                params![name],
                |_| Ok(()),
            )
            .is_ok()
        };
        assert!(!active("r2"));
        assert!(active("r1"), "运行中任务不受他人 names 请求影响");

        // 全部停止：运行中的 r1 被标记
        let r = call(&state, "stop_syncs", json!({})).unwrap();
        assert_eq!(r["stopRequested"], json!(["r1"]));
        assert!(state.stop_requested("r1"));

        // 日志以 mcp 为操作人写入
        let operator: String = {
            let conn = lock(&state.conn);
            conn.query_row(
                "SELECT operator FROM operation_logs ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!(operator, "mcp");
        std::fs::remove_dir_all(&root).ok();
    }
}
