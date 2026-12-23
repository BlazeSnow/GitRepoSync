import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { api } from "@/lib/api";
import type { Repo, SyncRun, SyncStatus } from "@/lib/types";
import { formatDateTime, formatDuration } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";

const runBadge: Record<
  SyncStatus,
  { key: string; variant: "secondary" | "success" | "destructive" | "outline" }
> = {
  idle: { key: "statusIdle", variant: "outline" },
  running: { key: "statusRunning", variant: "secondary" },
  success: { key: "statusSuccess", variant: "success" },
  failed: { key: "statusFailed", variant: "destructive" },
  stopped: { key: "statusStopped", variant: "outline" },
};

/** 仓库详情弹窗（只读）：仓库配置由 git remote 管理，软件不代管 */
export function RepoDetailDialog({
  repo,
  token,
  onClose,
}: {
  repo: Repo;
  token: string;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [runs, setRuns] = useState<SyncRun[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  const loadRuns = useCallback(async () => {
    try {
      const list = await api.listSyncRuns(token, repo.name, 20);
      setRuns(list);
      setError("");
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, [token, repo.name]);

  // 打开时加载；仓库状态变化（如本次同步结束）时自动刷新历史
  useEffect(() => {
    void loadRuns();
  }, [loadRuns, repo.lastStatus]);

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="max-h-[85vh] overflow-y-auto">
        {/* min-w-0：弹窗为 grid 容器，网格子项默认 min-width:auto 会让
            不可断行的长 URL 把轨道撑出弹窗边框，truncate 因此失效 */}
        <DialogHeader className="min-w-0">
          <DialogTitle className="truncate">{repo.name}</DialogTitle>
          <DialogDescription>{t("detailReadOnlyDesc")}</DialogDescription>
        </DialogHeader>
        <div className="min-w-0 space-y-4">
          <div className="space-y-1.5">
            <Label>origin（{t("fieldSource")}）</Label>
            <code className="block truncate rounded-md border bg-muted/50 px-3 py-2 font-mono text-xs">
              {repo.source || t("notConfigured")}
            </code>
          </div>
          <div className="space-y-1.5">
            <Label>{t("fieldTarget")}</Label>
            {repo.targets.length === 0 ? (
              <p className="text-sm text-muted-foreground">{t("notConfigured")}</p>
            ) : (
              <div className="space-y-1.5">
                {repo.targets.map((tg) => (
                  <div key={tg.remote} className="flex items-center gap-2">
                    <code className="w-28 shrink-0 truncate rounded-md border bg-muted/50 px-2 py-2 font-mono text-xs">
                      {tg.remote}
                    </code>
                    <code className="min-w-0 flex-1 truncate rounded-md border bg-muted/50 px-3 py-2 font-mono text-xs">
                      {tg.url}
                    </code>
                  </div>
                ))}
              </div>
            )}
          </div>
          <div className="space-y-1.5">
            <div className="flex items-center justify-between">
              <Label>{t("syncHistory")}</Label>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => void loadRuns()}
              >
                {t("refresh")}
              </Button>
            </div>
            {error ? (
              <p className="text-xs text-destructive">{error}</p>
            ) : !loading && runs.length === 0 ? (
              <p className="text-sm text-muted-foreground">{t("syncHistoryEmpty")}</p>
            ) : (
              <div className="max-h-56 space-y-2 overflow-y-auto pr-1">
                {runs.map((run) => {
                  const badge = runBadge[run.status] ?? runBadge.idle;
                  return (
                    <div key={run.id} className="space-y-1 rounded-md border px-3 py-2">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-2">
                          <Badge variant={badge.variant}>{t(badge.key)}</Badge>
                          <span className="text-xs text-muted-foreground">
                            {formatDateTime(run.startedAt)}
                          </span>
                        </div>
                        <span className="text-xs text-muted-foreground">
                          {formatDuration(run.finishedAt - run.startedAt)} · {run.operator}
                        </span>
                      </div>
                      {run.status !== "success" && run.message ? (
                        <p className="whitespace-pre-wrap break-words text-xs text-muted-foreground">
                          {run.message}
                        </p>
                      ) : null}
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {t("close")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
