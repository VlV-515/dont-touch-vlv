import { describe as suite, expect, test } from 'vitest';
import { clock, dayBars, describe, fromTime, nextTab, palette, spoken, toDate, toTime, translate, WEEK, weekday } from './logic';
import texts from './texts.json';

suite('texts', () => {
  test('both languages have the same keys', () => {
    expect(Object.keys(texts.es)).toEqual(Object.keys(texts.en));
    expect(translate('es', 'lockNow')).toBe('Bloquear ahora');
  });
  test('events are described in the language of the app', () => {
    expect(describe('en', { kind: 'key', detail: '⌘V' })).toBe('Key: ⌘V');
    expect(describe('es', { kind: 'scrollUp', detail: null })).toBe('Desplazamiento hacia arriba');
  });
  test('shortcuts can be read aloud', () => expect(spoken(['⌥', '⌘', 'L'])).toBe('Option Command L'));
});

suite('schedule', () => {
  test('times go both ways', () => {
    for (const minutes of [0, 545, 1439]) expect(fromTime(toTime(minutes))).toBe(minutes);
    expect(toTime(545)).toBe('09:05');
    expect(fromTime('')).toBeNull();
  });
  test('the bar covers the hours, also overnight', () => {
    expect(dayBars({ start: 360, end: 720 })).toEqual([[25, 25]]);
    expect(dayBars({ start: 1080, end: 360 })).toEqual([[0, 25], [75, 25]]);
    expect(dayBars({ start: 60, end: 60 })).toEqual([[0, 100]]);
  });
  test('the week starts on Monday', () => {
    expect(WEEK.map((day) => weekday('en', day, 'short'))).toEqual(['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun']);
  });
});

test('dates count from 2001', () => {
  expect(toDate(0).toISOString()).toBe('2001-01-01T00:00:00.000Z');
  expect(clock('es', 0)).toMatch(/\d+:00:00/);
});

test('the system theme follows macOS', () => {
  expect([palette('system', true), palette('system', false), palette('dark', true)]).toEqual(['light', 'dark', 'dark']);
});

test('arrows move between tabs and wrap', () => {
  expect(nextTab(['a', 'b'], 'b', 'ArrowDown')).toBe('a');
  expect(nextTab(['a', 'b'], 'a', 'ArrowUp')).toBe('b');
  expect(nextTab(['a', 'b'], 'a', 'x')).toBeNull();
});
