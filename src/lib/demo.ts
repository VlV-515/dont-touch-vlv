/** Fictional answers to review the interface in a browser, without the app (`npm run dev`). */
import type { Activity, Group, State, Session } from './types';

const query = new URLSearchParams(location.search);

const state: State = {
  language: query.get('language') === 'es' ? 'es' : 'en',
  theme: query.get('theme') === 'light' ? 'light' : 'dark',
  icon: 'eye',
  toggles: { showPreferencesOnLaunch: true, launchAtLogin: false, keepMacAwake: true, idleLockEnabled: true },
  idleMinutes: 5,
  shortcut: ['⌥', '⌘', 'L'],
  recording: false,
  shortcutTaken: false,
  lockSound: 'softChime',
  unlockSound: 'none',
  schedule: { enabled: true, days: [2, 3, 4, 5, 6], start: 540, end: 1080, active: true },
  trusted: query.get('trusted') !== 'no',
  loginItem: 'off',
  loginError: false,
  version: '0.0.0',
};

const DAY = 86_400;
const START = 788_000_000;
let sessions: Session[] = Array.from({ length: 24 }, (_, i) => {
  const startedAt = START - i * DAY * 0.7;
  return { id: String(i), startedAt, endedAt: startedAt + 95 + i * 40 };
});

function groups(id: string): Group[] {
  const { startedAt, endedAt } = sessions.find((session) => session.id === id)!;
  return [
    { date: startedAt + 4, kind: 'primaryClick', detail: null, count: 2 },
    { date: startedAt + 9, kind: 'key', detail: 'SPACE', count: 6 },
    { date: startedAt + 15, kind: 'key', detail: '⌘TAB', count: 1 },
    { date: startedAt + 21, kind: 'scrollDown', detail: null, count: 38 },
    { date: startedAt + 40, kind: 'secondaryClick', detail: null, count: 1 },
    { date: startedAt + 52, kind: 'key', detail: 'LEFT ARROW', count: 3 },
    { date: endedAt!, kind: 'unlockAccepted', detail: null, count: 1 },
  ];
}

const commands: Record<string, (args: never) => unknown> = {
  set_toggle: ({ key, on }: { key: keyof State['toggles']; on: boolean }) => void (state.toggles[key] = on),
  set_idle_minutes: ({ minutes }: { minutes: number }) => void (state.idleMinutes = Math.min(60, Math.max(1, minutes))),
  set_icon: (args: Pick<State, 'icon'>) => void Object.assign(state, args),
  set_language: (args: Pick<State, 'language'>) => void Object.assign(state, args),
  set_theme: (args: Pick<State, 'theme'>) => void Object.assign(state, args),
  set_schedule: (args: Pick<State, 'schedule'>) => void Object.assign(state, args),
  set_sound: ({ unlock, sound }: { unlock: boolean; sound: State['lockSound'] }) =>
    void (state[unlock ? 'unlockSound' : 'lockSound'] = sound),
  set_passcode: ({ code }: { code: string }) => /^[\p{L}\d]{3,32}$/u.test(code),
  record: ({ on }: { on: boolean }) => void (state.recording = on),
  clear_shortcut: () => void (state.shortcut = []),
  restore_shortcut: () => void (state.shortcut = ['⌥', '⌘', 'L']),
  request_accessibility: () => void (state.trusted = true),
  sessions: (): Activity => ({ sessions, damaged: false }),
  session: ({ id }: { id: string }) => groups(id),
  clear_activity: () => void (sessions = []),
  state: () => state,
};

let notify: (state: State) => void = () => {};

export const demo = {
  async invoke(command: string, args: unknown = {}): Promise<unknown> {
    const answer = commands[command]?.(args as never);
    notify(structuredClone(state));
    return structuredClone(answer);
  },
  listen(callback: (state: State) => void) {
    notify = callback;
    addEventListener('keydown', (event) => {
      if (!state.recording || ['Control', 'Alt', 'Shift', 'Meta'].includes(event.key)) return;
      event.preventDefault();
      const modifiers = [event.ctrlKey && '⌃', event.altKey && '⌥', event.shiftKey && '⇧', event.metaKey && '⌘'];
      const keys = modifiers.filter((key) => key !== false);
      if (keys.length && event.key !== 'Escape') state.shortcut = [...keys, event.key.toUpperCase()];
      state.recording = false;
      notify(structuredClone(state));
    });
  },
};
