/** Rules that need no screen. */
import texts from './texts.json';
import type { Group, Language, Schedule, Theme } from './types';

export type TextKey = keyof (typeof texts)['en'];

/** Texts come from `crates/core/src/localization.rs`; a Rust test keeps the file in sync. */
export const translate = (language: Language, key: TextKey): string => texts[language][key];

/** The palette to paint: `system` follows macOS. */
export const palette = (theme: Theme, systemIsLight: boolean): 'dark' | 'light' =>
  theme === 'system' ? (systemIsLight ? 'light' : 'dark') : theme;

const NAMES: Record<string, string> = {
  '⌃': 'Control',
  '⌥': 'Option',
  '⇧': 'Shift',
  '⌘': 'Command',
  '←': 'Left',
  '→': 'Right',
  '↓': 'Down',
  '↑': 'Up',
  '↩': 'Return',
  '⇥': 'Tab',
  '⌫': 'Delete',
  '⎋': 'Escape',
};

/** Reads a shortcut aloud: `⌥ ⌘ L` is "Option Command L". */
export const spoken = (keys: string[]): string => keys.map((key) => NAMES[key] ?? key).join(' ');

/** The tab that an arrow key leads to, or `null` for other keys. */
export function nextTab<T>(tabs: readonly T[], current: T, key: string): T | null {
  const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[key];
  if (!step) return null;
  return tabs[(tabs.indexOf(current) + step + tabs.length) % tabs.length];
}

const DAY = 24 * 60;

/** Minutes since midnight as a time field needs them: 545 is "09:05". */
export const toTime = (minutes: number): string =>
  [Math.floor(minutes / 60), minutes % 60].map((part) => String(part).padStart(2, '0')).join(':');

/** Minutes since midnight, or `null` for an incomplete time. */
export function fromTime(time: string): number | null {
  const match = /^(\d\d):(\d\d)/.exec(time);
  return match ? Number(match[1]) * 60 + Number(match[2]) : null;
}

/** The parts of a day that the hours cover, as percentages: `[start, width]`. */
export function dayBars({ start, end }: Pick<Schedule, 'start' | 'end'>): [number, number][] {
  const bar = (from: number, to: number): [number, number] => [(from / DAY) * 100, ((to - from) / DAY) * 100];
  if (start === end) return [bar(0, DAY)];
  return start < end ? [bar(start, end)] : [bar(0, end), bar(start, DAY)];
}

/** Monday first, with the numbers of macOS: 1 is Sunday. */
export const WEEK = [2, 3, 4, 5, 6, 7, 1];

/** Name of a weekday. January 7, 2001 was a Sunday. */
export const weekday = (language: Language, day: number, style: 'short' | 'long'): string =>
  new Intl.DateTimeFormat(language, { weekday: style, timeZone: 'UTC' }).format(Date.UTC(2001, 0, 6 + day));

/** The activity counts seconds from January 1, 2001. */
export const toDate = (seconds: number): Date => new Date(Date.UTC(2001, 0, 1) + seconds * 1000);

export const day = (language: Language, seconds: number): string =>
  new Intl.DateTimeFormat(language, { dateStyle: 'medium' }).format(toDate(seconds));

export const clock = (language: Language, seconds: number): string =>
  new Intl.DateTimeFormat(language, { timeStyle: 'medium' }).format(toDate(seconds));

/** What a group of events says, such as "Key: ⌘V". */
export function describe(language: Language, { kind, detail }: Pick<Group, 'kind' | 'detail'>): string {
  return kind === 'key' ? translate(language, 'keyPressed').replace('%@', detail ?? '') : translate(language, kind);
}
