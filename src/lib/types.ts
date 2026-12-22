/** Mirrors `State` in `src-tauri/src/commands.rs`. */
export type Language = 'en' | 'es';
export type Theme = 'dark' | 'light' | 'system';
export type Sound = 'none' | 'softChime' | 'alert';
export type IconPair = 'eye' | 'lock' | 'keyboard' | 'hand' | 'power';
export type PageName = 'profile' | 'project' | 'sourceForge' | 'license';
export type ToggleKey = 'showPreferencesOnLaunch' | 'launchAtLogin' | 'keepMacAwake' | 'idleLockEnabled';

export interface Schedule {
  enabled: boolean;
  /** 1 is Sunday and 7 is Saturday. */
  days: number[];
  /** Minutes since midnight. */
  start: number;
  end: number;
  /** Whether it allows automatic actions now. Rust decides it. */
  active: boolean;
}

export interface State {
  language: Language;
  theme: Theme;
  icon: IconPair;
  toggles: Record<ToggleKey, boolean>;
  idleMinutes: number;
  /** Symbols of the shortcut; empty when there is none. */
  shortcut: string[];
  recording: boolean;
  shortcutTaken: boolean;
  lockSound: Sound;
  unlockSound: Sound;
  schedule: Schedule;
  trusted: boolean;
  loginItem: 'off' | 'on' | 'approval';
  loginError: boolean;
  version: string;
}

export type Kind =
  | 'key'
  | 'primaryClick'
  | 'secondaryClick'
  | 'otherClick'
  | 'scrollUp'
  | 'scrollDown'
  | 'unlockAccepted'
  | 'lockStopped';

/** Dates are seconds since 2001, as in the activity file. */
export interface Session {
  id: string;
  startedAt: number;
  endedAt: number | null;
}

export interface Activity {
  sessions: Session[];
  damaged: boolean;
}

/** Equal events in a row. */
export interface Group {
  date: number;
  kind: Kind;
  detail: string | null;
  count: number;
}
