// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { App } from "./App.tsx";

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: vi.fn(() => Promise.resolve("9.8.7")),
}));

const never = () => new Promise<string>(() => {});

afterEach(cleanup);

describe("App", () => {
  it("shows the app name as the page heading", () => {
    render(<App loadVersion={never} />);
    expect(
      screen.getByRole("heading", { level: 1, name: "E6 Code" }),
    ).toBeDefined();
  });

  it("shows the version it loads", async () => {
    render(<App loadVersion={() => Promise.resolve("1.2.3")} />);
    expect(await screen.findByText("Version 1.2.3")).toBeDefined();
  });

  it("reads the version from the app's own version setting by default", async () => {
    render(<App />);
    expect(await screen.findByText("Version 9.8.7")).toBeDefined();
  });

  it("shows nothing but the name and the version", async () => {
    const { container } = render(
      <App loadVersion={() => Promise.resolve("1.2.3")} />,
    );
    await screen.findByText("Version 1.2.3");
    expect(container.textContent).toBe("E6 CodeVersion 1.2.3");
  });

  it("shows only the name when the version can't be read", async () => {
    const report = vi.spyOn(console, "error").mockImplementation(() => {});
    const failed = Promise.reject(new Error("no version"));
    const { container } = render(<App loadVersion={() => failed} />);
    await failed.catch(() => {});
    expect(container.textContent).toBe("E6 Code");
    expect(report).toHaveBeenCalledOnce();
    report.mockRestore();
  });
});
