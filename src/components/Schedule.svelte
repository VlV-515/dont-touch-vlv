<script lang="ts">
  import { CircleCheck, CirclePause } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import { dayBars, fromTime, toTime, WEEK, weekday } from '../lib/logic';
  import type { Schedule, State } from '../lib/types';

  const { state: app }: { state: State } = $props();
  const schedule = $derived(app.schedule);
  const change = (part: Partial<Schedule>) => void actions.schedule({ ...schedule, ...part });
  const HOURS = [0, 6, 12, 18, 24];

  function toggleDay(day: number) {
    const on = schedule.days.includes(day);
    change({ days: on ? schedule.days.filter((other) => other !== day) : [...schedule.days, day] });
  }

  function setTime(key: 'start' | 'end', input: HTMLInputElement) {
    const minutes = fromTime(input.value);
    if (minutes === null) input.value = toTime(schedule[key]);
    else change({ [key]: minutes });
  }
</script>

<section class="group">
  <label class="card line main">
    <span>{t('scheduleEnabled')}<span class="hint">{t('scheduleDetail')}</span></span>
    <input class="switch" type="checkbox" role="switch" checked={schedule.enabled} onchange={(event) => change({ enabled: event.currentTarget.checked })} />
  </label>
</section>

<fieldset disabled={!schedule.enabled}>
  <section class="group">
    <h2>{t('scheduleDays')}</h2>
    <div class="days">
      {#each WEEK as day (day)}
        <button class="key" aria-pressed={schedule.days.includes(day)} aria-label={weekday(app.language, day, 'long')} onclick={() => toggleDay(day)}>{weekday(app.language, day, 'short')}</button>
      {/each}
    </div>
    {#if !schedule.days.length}<p class="hint warn">{t('scheduleNoDays')}</p>{/if}
  </section>

  <section class="group">
    <h2>{t('scheduleHours')}</h2>
    <div class="card hours">
      <div class="times">
        {#each [['start', 'scheduleFrom'], ['end', 'scheduleTo']] as const as [key, text] (key)}
          <label>{t(text)}<input type="time" required value={toTime(schedule[key])} onchange={(event) => setTime(key, event.currentTarget)} /></label>
        {/each}
      </div>
      <div class="bar" aria-hidden="true">
        {#each dayBars(schedule) as [left, width], index (index)}<i style:left="{left}%" style:width="{width}%"></i>{/each}
      </div>
      <div class="scale" aria-hidden="true">{#each HOURS as hour (hour)}<span>{hour}</span>{/each}</div>
      {#if schedule.end < schedule.start}<p class="hint">{t('scheduleOvernight')}</p>{/if}
      {#if schedule.end === schedule.start}<p class="hint">{t('scheduleAllDay')}</p>{/if}
    </div>
  </section>
</fieldset>

{#if schedule.enabled}
  <p class={['now', { active: schedule.active }]} role="status">
    {#if schedule.active}<CircleCheck size={17} />{t('scheduleActiveNow')}{:else}<CirclePause size={17} />{t('scheduleInactiveNow')}{/if}
  </p>
{/if}

<style>
  fieldset { margin: 0; padding: 0; border: 0; }
  fieldset:disabled { opacity: 0.45; }
  fieldset:disabled :is(button, input) { opacity: 1; }
  .main .hint { display: block; margin-top: 4px; }
  .days { display: grid; grid-template-columns: repeat(7, 1fr); gap: 8px; padding-bottom: 3px; }
  .days .key { height: 46px; border-radius: 10px; font-weight: 600; text-transform: capitalize; }
  .days .key[aria-pressed='false'] { color: var(--muted); }
  .warn { margin-top: 10px; color: var(--accent-ink); }
  .hours { padding: 14px; }
  .times { display: flex; gap: 28px; }
  .times label { display: flex; align-items: center; gap: 10px; }
  .times input { height: 32px; padding: 0 10px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); font-variant-numeric: tabular-nums; }
  .bar { position: relative; height: 12px; margin-top: 18px; border-radius: 6px; background: var(--raised); overflow: hidden; }
  .bar i { position: absolute; inset-block: 0; background: var(--key-gold); }
  .scale { display: flex; justify-content: space-between; margin-top: 5px; color: var(--muted); font-size: 11px; font-variant-numeric: tabular-nums; }
  .hours .hint { margin-top: 10px; }
  .now { display: flex; align-items: center; gap: 8px; margin-top: 20px; color: var(--accent-ink); }
  .now.active { color: var(--added); }
</style>
