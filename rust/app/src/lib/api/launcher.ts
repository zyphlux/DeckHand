/**
 * Launcher discovery for the launch-tile editor: installed apps, shell icons and
 * native file pickers. Read-only; starting a target still goes through `launch.run`.
 */
import { invoke } from "@tauri-apps/api/core";
import { shouldUseMock } from "$lib/api/client";

export interface InstalledApp {
  Name: string;
  /** `shell:AppsFolder\<id>` or a URL; always accepted by the host allow-list. */
  Target: string;
}

const MOCK_APPS: InstalledApp[] = [
  { Name: "Calculator", Target: "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App" },
  { Name: "File Explorer", Target: "shell:AppsFolder\\Microsoft.Windows.Explorer" },
  { Name: "Notepad", Target: "shell:AppsFolder\\Microsoft.WindowsNotepad_8wekyb3d8bbwe!App" },
  { Name: "Steam", Target: "shell:AppsFolder\\{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Steam\\steam.exe" },
  { Name: "Visual Studio Code", Target: "shell:AppsFolder\\Microsoft.VisualStudioCode" },
  { Name: "微信", Target: "shell:AppsFolder\\{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}\\Tencent\\Weixin\\Weixin.exe" },
];

/** Tabs of the launch picker. */
export type PickerTab = "apps" | "settings" | "tools";

export interface SystemTool {
  /** Key into TOOL_META in lib/launcher/system-targets. */
  Key: string;
  Target: string;
}

const MOCK_TOOLS: SystemTool[] = ["control", "taskmgr", "devmgmt", "services", "ncpa", "cmd"].map(
  (Key) => ({ Key, Target: ["C:", "Windows", "System32", `${Key}.exe`].join("\\") })
);

let toolsPromise: Promise<SystemTool[]> | null = null;

/** Classic Windows tools that exist on this machine. */
export function listSystemTools(): Promise<SystemTool[]> {
  toolsPromise ??= (
    shouldUseMock() ? Promise.resolve(MOCK_TOOLS) : invoke<SystemTool[]>("system_tools")
  ).catch((err: unknown) => {
    toolsPromise = null;
    throw err instanceof Error ? err : new Error(String(err));
  });
  return toolsPromise;
}

let appsPromise: Promise<InstalledApp[]> | null = null;
const iconCache = new Map<string, Promise<string | null>>();

export function listApps(refresh = false): Promise<InstalledApp[]> {
  if (refresh || !appsPromise) {
    appsPromise = (
      shouldUseMock()
        ? Promise.resolve(MOCK_APPS.slice())
        : invoke<InstalledApp[]>("apps_list", { refresh })
    ).catch((err: unknown) => {
      appsPromise = null; // let the next open retry
      throw err instanceof Error ? err : new Error(String(err));
    });
  }
  return appsPromise;
}

/** PNG data URL of the target's icon, or null for URLs, settings pages and failures. */
export function appIcon(target: string | null | undefined): Promise<string | null> {
  const key = target?.trim() ?? "";
  if (!key || shouldUseMock() || /^(https?|ms-settings):/i.test(key)) {
    return Promise.resolve(null);
  }
  let hit = iconCache.get(key);
  if (!hit) {
    hit = invoke<string | null>("app_icon", { target: key }).catch(() => null);
    iconCache.set(key, hit);
  }
  return hit;
}

/** Show the system picker. Resolves null when the user cancels. */
export async function pickLaunchTarget(folder: boolean, title: string): Promise<string | null> {
  if (shouldUseMock()) {
    return folder ? "C:\\Users\\Public\\Documents" : "C:\\Windows\\notepad.exe";
  }
  try {
    return await invoke<string | null>("pick_launch_target", { folder, title });
  } catch (err) {
    throw err instanceof Error ? err : new Error(String(err));
  }
}
