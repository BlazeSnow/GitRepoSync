import { expect, it } from "vitest";
import { cn, formatDateTime, formatDuration } from "./utils";

it("cn 合并类名，条件类名与冲突类名正确处理", () => {
  expect(cn("a", "b")).toBe("a b");
  expect(cn("a", false && "b", "c")).toBe("a c");
  // tailwind-merge：同一属性的后者优先保留
  expect(cn("p-2", "p-4")).toBe("p-4");
  expect(cn("px-2 py-1", "px-4")).toBe("py-1 px-4");
});

it("formatDuration 按秒/分秒/时分格式化非负耗时", () => {
  expect(formatDuration(0)).toBe("0s");
  expect(formatDuration(12_300)).toBe("12s");
  expect(formatDuration(65_000)).toBe("1m 05s");
  expect(formatDuration(3_720_000)).toBe("1h 02m");
  expect(formatDuration(-500)).toBe("0s");
});

it("formatDateTime 输出本地 YYYY-MM-DD HH:mm:ss", () => {
  expect(formatDateTime(new Date(2026, 0, 2, 3, 4, 5).getTime())).toBe("2026-01-02 03:04:05");
});
