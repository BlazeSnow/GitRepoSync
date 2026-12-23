import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Repo, SyncRun } from "@/lib/types";
import { RepoDetailDialog } from "./RepoDetailDialog";

vi.mock("@/lib/api", () => ({
  api: {
    listSyncRuns: vi.fn(),
  },
}));

import { api } from "@/lib/api";

// i18n 词典初始化通常由 main.tsx 引入；组件测试需显式导入副作用模块
import "@/i18n";

// vitest 非 globals 模式下 testing-library 不自动卸载，需手动清理
afterEach(cleanup);

beforeEach(async () => {
  vi.clearAllMocks();
  vi.mocked(api.listSyncRuns).mockResolvedValue([]);
  localStorage.clear();
  const { default: i18next } = await import("i18next");
  await i18next.changeLanguage("zh");
});

const repo: Repo = {
  name: "demo",
  source: "https://github.com/u/demo.git",
  lastSynced: null,
  lastStatus: "idle",
  lastMessage: null,
  targets: [
    { remote: "backup", url: "https://gitlab.com/u/demo.git", lastStatus: "idle", lastMessage: null, lastSynced: null },
  ],
};

function run(partial: Partial<SyncRun>): SyncRun {
  return {
    id: 1,
    repoName: "demo",
    status: "success",
    message: null,
    operator: "admin",
    startedAt: new Date(2026, 0, 2, 3, 4, 5).getTime(),
    finishedAt: new Date(2026, 0, 2, 3, 4, 5).getTime() + 12_000,
    ...partial,
  };
}

it("只读详情：标题为仓库名，源与目标只读展示，无任何输入与保存按钮", () => {
  render(<RepoDetailDialog repo={repo} token="tok" onClose={vi.fn()} />);
  expect(screen.getByText("demo")).toBeInTheDocument();
  expect(screen.getByText("https://github.com/u/demo.git")).toBeInTheDocument();
  expect(screen.getByText("https://gitlab.com/u/demo.git")).toBeInTheDocument();
  // 只读：无输入框、无保存按钮，也无删除入口（删除已随仓库代管一起移除）
  expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "保存" })).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "删除仓库" })).not.toBeInTheDocument();
});

it("关闭回调", () => {
  const onClose = vi.fn();
  render(<RepoDetailDialog repo={repo} token="tok" onClose={onClose} />);
  fireEvent.click(screen.getByRole("button", { name: "关闭" }));
  expect(onClose).toHaveBeenCalledTimes(1);
});

it("无目标的仓库显示「未配置」占位", () => {
  render(<RepoDetailDialog repo={{ ...repo, targets: [] }} token="tok" onClose={vi.fn()} />);
  expect(screen.getAllByText("未配置").length).toBeGreaterThan(0);
});

it("同步历史：按仓库拉取并展示状态、耗时、操作人与失败原因（成功汇总默认不展开）", async () => {
  vi.mocked(api.listSyncRuns).mockResolvedValue([
    run({
      id: 2,
      status: "failed",
      message: "推送到 backup 失败：完整错误详情",
      operator: "mcp",
      finishedAt: run({}).startedAt + 65_000,
    }),
    run({ id: 1, status: "success", message: "拉取完成、推送完成", operator: "admin" }),
  ]);
  render(<RepoDetailDialog repo={repo} token="tok" onClose={vi.fn()} />);

  expect(await screen.findByText("推送到 backup 失败：完整错误详情")).toBeInTheDocument();
  expect(api.listSyncRuns).toHaveBeenCalledWith("tok", "demo", 20);
  expect(screen.getByText("失败")).toBeInTheDocument();
  expect(screen.getByText("成功")).toBeInTheDocument();
  expect(screen.getByText(/mcp/)).toBeInTheDocument();
  expect(screen.getByText(/admin/)).toBeInTheDocument();
  expect(screen.getByText(/1m 05s/)).toBeInTheDocument();
  expect(screen.queryByText("拉取完成、推送完成")).not.toBeInTheDocument();

  // 手动刷新按钮重新拉取
  fireEvent.click(screen.getByRole("button", { name: "刷新" }));
  await waitFor(() => expect(api.listSyncRuns).toHaveBeenCalledTimes(2));
});

it("同步历史：无记录时显示空态；仓库状态从 running 变化后自动刷新", async () => {
  const { rerender } = render(
    <RepoDetailDialog repo={{ ...repo, lastStatus: "running" }} token="tok" onClose={vi.fn()} />,
  );
  expect(await screen.findByText("暂无同步记录")).toBeInTheDocument();

  vi.mocked(api.listSyncRuns).mockResolvedValue([run({ id: 9, status: "failed", message: "最新错误" })]);
  rerender(<RepoDetailDialog repo={{ ...repo, lastStatus: "failed" }} token="tok" onClose={vi.fn()} />);
  expect(await screen.findByText("最新错误")).toBeInTheDocument();
});
