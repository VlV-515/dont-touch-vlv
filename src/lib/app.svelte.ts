/** State of the window. Rust owns it: actions ask for a change and the new state comes back. */
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { palette, translate, type TextKey } from './logic';
import type { Activity, Group, IconPair, Language, PageName, Schedule, Sound, State, Theme, ToggleKey } from './types';

export const PANES = ['general', 'security', 'schedule', 'activity', 'about'] as const;
export type Pane = (typeof PANES)[number];

const asPane = (name: string): Pane => PANES.find((pane) => pane === name) ?? 'general';

export const app = $state<{ state: State | null; pane: Pane; error: string }>({
  state: null,
  pane: asPane(location.hash.slice(1)),
  error: '',
});

export const t = (key: TextKey): string => translate(app.state?.language ?? 'en', key);

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
  try {
    const result = isTauri() ? await invoke(command, args) : await (await import('./demo')).demo.invoke(command, args);
    app.error = '';
    return result as T;
  } catch (error) {
    app.error = String(error);
  }
}

/**
 * Leaves the focused field. While a code field has the focus, macOS hides the keys from other apps and
 * this app does not lock. WebKit only ends that when the selection moves to other text, so losing
 * the focus is not enough.
 */
export function leaveField() {
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  getSelection()?.collapse(document.getElementById('rest'), 0);
}

export function open(pane: Pane) {
  if (pane !== app.pane) leaveField();
  app.pane = pane;
}

const refresh = async () => {
  const state = await call<State>('state');
  if (state) app.state = state;
};

export const actions = {
  toggle: (key: ToggleKey, on: boolean) => call('set_toggle', { key, on }),
  idleMinutes: (minutes: number) => call('set_idle_minutes', { minutes }),
  icon: (icon: IconPair) => call('set_icon', { icon }),
  sound: (unlock: boolean, sound: Sound) => call('set_sound', { unlock, sound }),
  playSound: (sound: Sound) => call('play_sound', { sound }),
  schedule: (schedule: Schedule) => call('set_schedule', { schedule }),
  language: (language: Language) => call('set_language', { language }),
  theme: (theme: Theme) => call('set_theme', { theme }),
  passcode: (code: string) => call<boolean>('set_passcode', { code }),
  record: (on: boolean) => call('record', { on }),
  clearShortcut: () => call('clear_shortcut'),
  restoreShortcut: () => call('restore_shortcut'),
  async lockNow() {
    leaveField();
    // macOS takes a moment to notice.
    await new Promise((done) => setTimeout(done, 60));
    await call('lock_now');
  },
  requestAccessibility: () => call('request_accessibility'),
  sessions: () => call<Activity>('sessions'),
  session: (id: string) => call<Group[]>('session', { id }),
  clearActivity: () => call('clear_activity'),
  open: (page: PageName) => call('open_page', { page }),
};

/** Connects the window. Permissions change outside the app, so focus reads them again. */
export async function start() {
  const light = matchMedia('(prefers-color-scheme: light)');
  const paint = () => (document.documentElement.dataset.theme = palette(app.state?.theme ?? 'system', light.matches));
  $effect.root(() => {
    $effect(() => {
      paint();
      document.documentElement.lang = app.state?.language ?? 'en';
    });
  });
  light.addEventListener('change', paint);
  addEventListener('focus', () => void refresh());
  // The schedule starts and ends on its own.
  setInterval(() => app.pane === 'schedule' && void refresh(), 15_000);

  if (isTauri()) {
    await listen<State>('state', (event) => (app.state = event.payload));
    await listen<string>('pane', (event) => open(asPane(event.payload)));
  } else {
    (await import('./demo')).demo.listen((state) => (app.state = state));
  }
  await refresh();
}
