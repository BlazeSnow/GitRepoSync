# Git Repo Sync 后端文案（中文，默认与回落语言）。
# 键为 kebab-case；带参用 {$name} 占位。英文包为 locales/en-US/main.ftl。

# ---------- 认证 ----------
invalid-credentials = 用户名或密码错误
login-failed-log = 登录失败：用户名或密码错误
session-expired = 登录已失效，请重新登录
new-password-too-short = 新密码长度至少为 6 个字符
user-not-found = 用户不存在
wrong-password = 当前密码不正确
log-login = 登录
log-logout = 退出登录
log-change-password = 修改密码

# ---------- 仓库 ----------
repo-not-found = 仓库不存在
repo-dir-not-exist = 本地目录不存在（仓库可能尚未克隆）：{$dir}

# ---------- 同步 ----------
log-sync-started = 开始同步仓库「{$name}」
log-sync-success = 仓库「{$name}」同步成功
log-sync-failed = 仓库「{$name}」同步失败
log-sync-failed-reason = 仓库「{$name}」同步失败：{$reason}
log-sync-stopped = 仓库「{$name}」已停止同步
log-sync-stopped-cmd = 停止同步
sync-no-source = 缺少源地址（origin），无法同步
sync-no-targets = 未配置备份远端，无法同步
step-clone = 从源地址克隆到本地中转目录
step-fetch = 从源地址拉取更新
step-lfs = 拉取 LFS 文件
step-submodule = 更新子模块
step-push = 推送到备份远端
push-target-failed = 推送到备份远端 {$remote} 失败：{$err}
warn-lfs-push = ⚠ LFS 对象预上传失败：{$err}
warn-lfs-config = ⚠ 写入 LFS locking 配置失败，已跳过：{$err}
lfs-skipped = 未检测到 git-lfs，已跳过 LFS 文件拉取
manually-stopped = 已手动停止同步
git-spawn-error = 无法启动 git 命令：{$err}（请确认已安装 Git 并将其加入 PATH）
git-timeout = git 命令执行超时（{$secs} 秒）
warn-submodule = ⚠ 子模块更新失败，已跳过：{$err}
warn-lfs-fetch = ⚠ LFS 文件拉取失败，备份中的 LFS 内容可能不完整：{$err}
git-wait-error = 等待 git 子进程退出失败
process-terminated = git 子进程已被终止

# ---------- 设置 ----------
base-dir-empty = 本地仓库目录不能为空
log-base-dir-changed = 修改本地仓库目录为 {$dir}
log-mcp-key-regenerated = 重新生成 MCP API Key

# ---------- MCP ----------
mcp-unauthorized = unauthorized: invalid API Key
mcp-method-not-found = method not found: {$method}
mcp-unknown-tool = unknown tool: {$tool}
mcp-internal-error = 内部错误：请求处理异常
log-mcp-sync = 通过 MCP 触发同步
log-mcp-sync-batch = 通过 MCP 批量触发同步（{$count} 个仓库）
sync-repos-no-selector = 需要提供 names（仓库名列表）或 days（同步范围天数）之一
sync-names-empty = names（仓库名列表）不能为空
log-mcp-base-dir-changed = 通过 MCP 修改本地仓库目录为 {$dir}

# ---------- MCP 工具描述 ----------
tool-list-repos = 列出本地仓库目录下的所有 Git 仓库（实时扫描）及其最近一次同步状态
tool-sync-repo = 立即开始同步指定仓库（异步执行，可通过 get_sync_status 查询进度）
tool-sync-repo-name = 仓库名（本地仓库目录下的子目录名）
tool-sync-repos = 批量触发同步：提供 names 按仓库名列表同步，或提供 days 按范围同步（0=全部仓库，N=最近 N 天未同步且含从未同步的仓库，与界面筛选范围一致）；未配置备份的仓库自动跳过，两者同时提供时优先使用 names。异步执行，可通过 get_sync_status 查询进度
tool-sync-repos-names = 仓库名列表（可选，与 days 二选一）
tool-sync-repos-days = 同步范围天数（可选；0=全部仓库，N=最近 N 天未同步且含从未同步的仓库）
tool-stop-syncs = 停止同步：终止排队中与运行中的同步任务（跨进程生效）
tool-stop-syncs-names = 要停止同步的仓库名列表（可选，缺省为全部活动任务）
tool-get-sync-status = 查询所有仓库的最近一次同步状态
tool-list-logs = 按时间倒序列出操作日志（操作、操作人、操作时间）
tool-list-logs-limit = 返回条数上限（可选，默认 200，最大 1000）
tool-list-sync-runs = 查询同步历史记录（每次同步的状态、开始与结束时间、操作人与完整失败原因，按时间倒序）
tool-list-sync-runs-name = 仓库名（可选；缺省查询全部仓库）
tool-list-sync-runs-limit = 返回条数上限（可选，默认 50，最大 500）
tool-get-base-dir = 查询本地仓库目录（本地中转仓库所在的父目录）
tool-set-base-dir = 修改本地仓库目录（本地中转仓库所在的父目录）
tool-set-base-dir-base-dir = 本地仓库目录的完整路径
