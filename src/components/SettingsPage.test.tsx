import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import "@testing-library/jest-dom/vitest";
import { afterEach, beforeAll, beforeEach, expect, it, vi } from "vitest";

// api 与系统对话框打桩：组件测试不触碰后端与原生对话框
vi.mock("@/lib/api", () => ({
  api: {
    getAppInfo: vi
      .fn()
      .mockResolvedValue({ name: "GitRepoSync", version: "0.0.0-test", os: "test" }),
    getBaseDir: vi.fn().mockResolvedValue("/home/u/repo"),
    setBaseDir: vi.fn(),
    changePassword: vi.fn(),
    regenerateMcpKey: vi.fn(),
  },
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));

// i18n 词典初始化通常由 main.tsx 引入；组件测试需显式导入副作用模块
import "@/i18n";
import i18next from "i18next";
import { SettingsPage } from "./SettingsPage";

// vitest 非 globals 模式下 testing-library 不自动卸载，需手动清理
afterEach(cleanup);

beforeAll(() => {
  // Radix Select 依赖的浏览器 API 在 jsdom 中缺失：滚动、尺寸观察与指针捕获打桩
  Element.prototype.scrollIntoView = vi.fn() as unknown as typeof Element.prototype.scrollIntoView;
  Element.prototype.hasPointerCapture = () => false;
  Element.prototype.setPointerCapture = () => {};
  Element.prototype.releasePointerCapture = () => {};
  class ResizeObserverStub {
    observe() {}
    unobserve() {}
    disconnect() {}
  }
  (globalThis as unknown as { ResizeObserver: unknown }).ResizeObserver = ResizeObserverStub;
});

beforeEach(async () => {
  vi.clearAllMocks();
  localStorage.clear();
  document.documentElement.className = "";
  // 主题检测依赖 matchMedia：桩为系统浅色
  vi.stubGlobal(
    "matchMedia",
    vi.fn().mockImplementation((query: string) => ({
      matches: false,
      media: query,
      addEventListener: () => {},
      removeEventListener: () => {},
    })),
  );
  await i18next.changeLanguage("zh");
});

afterEach(() => {
  vi.unstubAllGlobals();
});

it("渲染设置各分区：外观、语言、本地仓库目录、账户、软件信息", async () => {
  render(<SettingsPage token="tok" username="admin" />);
  expect(await screen.findByText("外观")).toBeInTheDocument();
  expect(screen.getByText("语言 / Language")).toBeInTheDocument();
  expect(screen.getByText("本地仓库目录")).toBeInTheDocument();
  expect(screen.getByText("账户")).toBeInTheDocument();
  expect(screen.getByText("软件信息")).toBeInTheDocument();
});

it("修改密码表单具备密码管理器语义：form 提交与 autocomplete 标注", async () => {
  render(<SettingsPage token="tok" username="admin" />);

  // readonly 用户名字段关联凭据，新旧密码用 current/new-password 区分
  const userInput = screen.getByLabelText("用户名") as HTMLInputElement;
  expect(userInput).toHaveAttribute("autocomplete", "username");
  expect(userInput).toHaveValue("admin");
  expect(userInput).toHaveAttribute("readonly");
  expect(screen.getByLabelText("当前密码")).toHaveAttribute("autocomplete", "current-password");
  expect(screen.getByLabelText("新密码")).toHaveAttribute("autocomplete", "new-password");
  expect(screen.getByLabelText("确认新密码")).toHaveAttribute("autocomplete", "new-password");

  // form 提交：回车或点击提交按钮触发 changePassword
  fireEvent.change(screen.getByLabelText("当前密码"), { target: { value: "admin123" } });
  fireEvent.change(screen.getByLabelText("新密码"), { target: { value: "newpass1" } });
  fireEvent.change(screen.getByLabelText("确认新密码"), { target: { value: "newpass1" } });
  const form = userInput.closest("form");
  expect(form).not.toBeNull();
  fireEvent.submit(form as HTMLFormElement);
  const { api } = await import("@/lib/api");
  await waitFor(() =>
    expect(api.changePassword).toHaveBeenCalledWith("tok", "admin123", "newpass1"),
  );
});

it("语言卡片：下拉切换 English 后界面文案切换，可切回中文", async () => {
  render(<SettingsPage token="tok" username="admin" />);
  // jsdom 下 Radix trigger 的指针类型初始为 touch：click 即打开下拉
  fireEvent.click(await screen.findByRole("combobox", { name: "语言 / Language" }));
  fireEvent.click(await screen.findByRole("option", { name: "English" }));
  // 界面文案随语言切换（外观卡片触发器的 aria-label 翻译）
  await waitFor(() =>
    expect(screen.getByRole("combobox", { name: "Appearance" })).toBeInTheDocument(),
  );
  // 切回中文
  fireEvent.click(screen.getByRole("combobox", { name: "语言 / Language" }));
  fireEvent.click(await screen.findByRole("option", { name: "中文" }));
  await waitFor(() =>
    expect(screen.getByRole("combobox", { name: "外观" })).toBeInTheDocument(),
  );
});

it("外观卡片：下拉选择深色立即应用 .dark 并持久化，浅色恢复", async () => {
  render(<SettingsPage token="tok" username="admin" />);
  // jsdom 下 Radix trigger 的指针类型初始为 touch：click 即打开下拉；
  // 选中选项走 onClick 路径（fireEvent.click）
  const openTheme = async (name: string) => {
    fireEvent.click(screen.getByRole("combobox", { name: "外观" }));
    fireEvent.click(await screen.findByRole("option", { name }));
  };

  await openTheme("深色");
  expect(document.documentElement.classList.contains("dark")).toBe(true);
  expect(localStorage.getItem("grs_theme")).toBe("dark");

  await openTheme("浅色");
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(localStorage.getItem("grs_theme")).toBe("light");

  // 跟随系统：系统为浅色（桩）时不加深色类
  await openTheme("跟随系统");
  expect(document.documentElement.classList.contains("dark")).toBe(false);
  expect(localStorage.getItem("grs_theme")).toBe("system");
});
