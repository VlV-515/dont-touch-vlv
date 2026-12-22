<script lang="ts">
  import { ArrowDown, ArrowUp, CircleStop, Keyboard, KeyRound, Moon, Mouse, Trash2 } from '@lucide/svelte';
  import { onMount } from 'svelte';
  import { actions, t } from '../lib/app.svelte';
  import { clock, day, describe } from '../lib/logic';
  import type { Activity, Group, State } from '../lib/types';

  const { state: app }: { state: State } = $props();
  const ICONS = {
    key: Keyboard,
    primaryClick: Mouse,
    secondaryClick: Mouse,
    otherClick: Mouse,
    scrollUp: ArrowUp,
    scrollDown: ArrowDown,
    unlockAccepted: KeyRound,
    lockStopped: CircleStop,
  };
  let activity = $state.raw<Activity | null>(null);
  let selected = $state<string | null>(null);
  let groups = $state.raw<Group[]>([]);
  let confirm = $state<HTMLDialogElement>()!;
  const session = $derived(activity?.sessions.find(({ id }) => id === selected));

  async function load() {
    activity = (await actions.sessions()) ?? { sessions: [], damaged: false };
    await select(activity.sessions[0]?.id ?? null);
  }

  async function select(id: string | null) {
    selected = id;
    const events = id === null ? [] : ((await actions.session(id)) ?? []);
    // A slower answer must not replace a newer choice.
    if (selected === id) groups = events;
  }

  async function clear() {
    confirm.close();
    await actions.clearActivity();
    await load();
  }

  onMount(load);
</script>

<div class="top">
  <p class="hint">{t('activityPrivacyDetail')}</p>
  <button class="button" disabled={!activity?.sessions.length} onclick={() => confirm.showModal()}><Trash2 size={14} />{t('clearActivity')}</button>
</div>
{#if activity?.damaged}<p class="hint warn" role="alert">{t('activityDamaged')}</p>{/if}

{#if activity && !activity.sessions.length}
  <div class="empty"><Moon size={34} /><p>{t('noActivity')}</p></div>
{:else if activity}
  <div class="card split">
    <ul class="list">
      {#each activity.sessions as { id, startedAt, endedAt } (id)}
        <li>
          <button aria-current={id === selected} onclick={() => void select(id)}>
            <strong>{day(app.language, startedAt)}</strong>
            <span>{clock(app.language, startedAt)} – {endedAt === null ? '—' : clock(app.language, endedAt)}</span>
          </button>
        </li>
      {/each}
    </ul>
    <div class="detail">
      {#if session}
        <header>
          <h2>{t('session')}</h2>
          <p class="muted">{t('started')}: {day(app.language, session.startedAt)}, {clock(app.language, session.startedAt)}</p>
          <p class="muted">{t('ended')}: {session.endedAt === null ? '—' : `${day(app.language, session.endedAt)}, ${clock(app.language, session.endedAt)}`}</p>
        </header>
        <ol>
          {#each groups as group, index (index)}
            {const Icon = $derived(ICONS[group.kind])}
            <li data-kind={group.kind}>
              <time>{clock(app.language, group.date)}</time><Icon size={14} /><span>{describe(app.language, group)}</span>
              {#if group.count > 1}<b>×{group.count}</b>{/if}
            </li>
          {/each}
        </ol>
      {/if}
    </div>
  </div>
{/if}

<dialog bind:this={confirm} aria-labelledby="confirm-clear">
  <p id="confirm-clear">{t('clearActivityConfirm')}</p>
  <div>
    <!-- svelte-ignore a11y_autofocus -->
    <button class="button" autofocus onclick={() => confirm.close()}>{t('cancel')}</button>
    <button class="button danger" onclick={clear}>{t('clearActivity')}</button>
  </div>
</dialog>

<style>
  .top { display: flex; align-items: center; justify-content: space-between; gap: 20px; margin: 10px 0 14px; }
  .warn { margin: -4px 0 12px; color: var(--accent-ink); }
  .empty { flex: 1; display: grid; place-content: center; justify-items: center; gap: 12px; color: var(--muted); }
  .split { flex: 1; min-height: 0; display: grid; grid-template-columns: 206px minmax(0, 1fr); overflow: hidden; }
  ul, ol { list-style: none; margin: 0; padding: 6px; overflow-y: auto; }
  .list { border-right: 1px solid var(--line); }
  /* Histories are long; rows out of sight are not laid out. */
  .list li { content-visibility: auto; contain-intrinsic-size: auto 50px; }
  .list button { display: grid; gap: 1px; width: 100%; padding: 7px 10px; border-radius: 8px; text-align: left; }
  .list button:hover { background: var(--raised); }
  .list button[aria-current='true'] { background: var(--raised); box-shadow: inset 3px 0 0 var(--accent); }
  .list strong { font-weight: 600; }
  .list span { color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; }
  .detail { display: flex; flex-direction: column; min-height: 0; }
  header { padding: 14px 16px 12px; border-bottom: 1px solid var(--line); }
  h2 { margin-bottom: 3px; font-size: 14px; font-weight: 650; }
  ol { flex: 1; padding: 8px 16px; }
  ol li { display: flex; align-items: center; gap: 10px; min-height: 28px; content-visibility: auto; contain-intrinsic-size: auto 28px; }
  time { min-width: 78px; color: var(--muted); font-size: 12px; font-variant-numeric: tabular-nums; }
  ol :global(svg) { color: var(--muted); }
  [data-kind="unlockAccepted"] :global(svg) { color: var(--added); }
  [data-kind="lockStopped"] :global(svg) { color: var(--danger); }
  b { padding: 0 7px; border-radius: 9px; background: var(--raised); color: var(--muted); font-size: 11px; font-weight: 600; }
  dialog { max-width: 340px; padding: 20px; border: 1px solid var(--line); border-radius: 14px; background: var(--panel); color: var(--ink); }
  dialog::backdrop { background: #0000008c; }
  dialog div { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
  .danger { background: var(--danger); border-color: var(--danger); color: var(--bg); font-weight: 600; }
</style>
