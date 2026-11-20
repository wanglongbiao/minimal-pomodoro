import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { applyStaticTranslations, setLang, t, type Lang } from "./i18n";
import { bindSettingsForm, refreshSettings } from "./settings-view";

type Phase = "work" | "shortBreak" | "longBreak";
type Status = "idle" | "running" | "paused";
type View = "timer" | "settings";

interface Snapshot {
  phase: Phase;
  status: Status;
  remainingSecs: number;
  totalSecs: number;
  completedWorkRounds: number;
  longBreakInterval: number;
  autoSwitch: boolean;
}

const $ = <T extends HTMLElement>(selector: string): T =>
  document.querySelector<T>(selector) as T;

function formatTime(secs: number): string {
  const minutes = Math.floor(secs / 60);
  const seconds = secs % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

function render(snapshot: Snapshot): void {
  const text = t();
  const phaseName =
    snapshot.phase === "work"
      ? text.phaseWork
      : snapshot.phase === "shortBreak"
        ? text.phaseShort
        : text.phaseLong;

  $<HTMLElement>("#phase-label").textContent = phaseName;
  $<HTMLElement>("#time").textContent = formatTime(snapshot.remainingSecs);

  const meta = $<HTMLElement>("#meta");
  const round = text.round(
    Math.min(snapshot.completedWorkRounds + 1, snapshot.longBreakInterval),
    snapshot.longBreakInterval,
  );
  const phaseMeta =
    snapshot.phase === "work"
      ? round
      : snapshot.phase === "shortBreak"
        ? text.shortBreakMeta
        : text.longBreakMeta;
  meta.textContent =
    snapshot.status === "paused" ? `${phaseMeta} · ${text.pausedSuffix}` : phaseMeta;

  const toggle = $<HTMLButtonElement>("#toggle-btn");
  toggle.textContent =
    snapshot.status === "idle"
      ? text.start
      : snapshot.status === "running"
        ? text.pause
        : text.resume;

  $<HTMLButtonElement>("#skip-btn").disabled = snapshot.status === "idle";

  document.body.dataset.status = snapshot.status;
  document.body.dataset.phase =
    snapshot.phase === "work"
      ? "work"
      : snapshot.phase === "shortBreak"
        ? "short"
        : "long";
}

async function setView(next: View): Promise<void> {
  $<HTMLElement>("#timer-view").classList.toggle("hidden", next !== "timer");
  $<HTMLElement>("#settings-view").classList.toggle("hidden", next !== "settings");
  await invoke("set_view", { view: next });
  if (next === "settings") {
    await refreshSettings();
  }
}

async function refreshSnapshot(): Promise<void> {
  render(await invoke<Snapshot>("get_snapshot"));
}

async function runCommand(command: string): Promise<void> {
  render(await invoke<Snapshot>(command));
}

$<HTMLButtonElement>("#toggle-btn").addEventListener("click", () => {
  void runCommand("toggle_timer");
});

$<HTMLButtonElement>("#skip-btn").addEventListener("click", () => {
  void runCommand("skip_phase");
});

$<HTMLButtonElement>("#reset-btn").addEventListener("click", () => {
  void runCommand("reset_cycle");
});

$<HTMLButtonElement>("#close-btn").addEventListener("click", () => {
  void invoke("minimize_window");
});

$<HTMLButtonElement>("#settings-btn").addEventListener("click", () => {
  void setView("settings");
});

bindSettingsForm({
  onBack: () => {
    void setView("timer");
  },
});

void listen<Snapshot>("timer-state", (event) => {
  render(event.payload);
});

void listen<string>("show-view", (event) => {
  if (event.payload === "settings") {
    void setView("settings");
  }
});

async function init(): Promise<void> {
  try {
    const lang = await invoke<Lang>("get_language");
    setLang(lang);
  } catch (err) {
    console.error("Failed to load language", err);
  }
  applyStaticTranslations();
  await refreshSnapshot();
}

void init();

window.addEventListener("focus", () => {
  void refreshSnapshot();
});

document.addEventListener("visibilitychange", () => {
  if (!document.hidden) {
    void refreshSnapshot();
  }
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") {
    void setView("timer");
  }
});