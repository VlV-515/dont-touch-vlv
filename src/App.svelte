<script lang="ts">
  import { CalendarClock, History, Info, LockKeyhole, ShieldCheck, SlidersHorizontal } from '@lucide/svelte';
  import { actions, app, open, PANES, t, type Pane } from './lib/app.svelte';
  import { nextTab } from './lib/logic';
  import About from './components/About.svelte';
  import Activity from './components/Activity.svelte';
  import General from './components/General.svelte';
  import Schedule from './components/Schedule.svelte';
  import Security from './components/Security.svelte';

  const ICONS = { general: SlidersHorizontal, security: ShieldCheck, schedule: CalendarClock, activity: History, about: Info };
  const VIEWS = { general: General, security: Security, schedule: Schedule, activity: Activity, about: About };
  let tabs = $state<HTMLElement>()!;

  function onkeydown(event: KeyboardEvent) {
    const next = nextTab<Pane>(PANES, app.pane, event.key);
    if (!next) return;
    event.preventDefault();
    open(next);
    tabs.querySelectorAll('button')[PANES.indexOf(next)].focus();
  }
</script>

{#if app.state}
  {const View = $derived(VIEWS[app.pane])}
  <!-- Where the selection goes when a field loses it, see `leaveField`. -->
  <span id="rest" aria-hidden="true">.</span>
  <div class="window">
    <aside data-tauri-drag-region>
      <div class="tabs" role="tablist" aria-orientation="vertical" aria-label={t('preferences')} tabindex="-1" bind:this={tabs} {onkeydown}>
        {#each PANES as pane (pane)}
          {const Icon = ICONS[pane]}
          <button id="tab-{pane}" role="tab" aria-selected={app.pane === pane} aria-controls="pane" tabindex={app.pane === pane ? 0 : -1} onclick={() => open(pane)}>
            <Icon size={16} />{t(pane)}
          </button>
        {/each}
      </div>
      <button class="key gold lock" onclick={actions.lockNow}><LockKeyhole size={16} />{t('lockNow')}</button>
    </aside>
    <main>
      <header data-tauri-drag-region><h1 data-tauri-drag-region>{t(app.pane)}</h1></header>
      <div id="pane" class={['pane', { fixed: app.pane === 'activity' }]} role="tabpanel" aria-labelledby="tab-{app.pane}">
        {#if app.error}<p class="error" role="alert">{app.error}</p>{/if}
        <View state={app.state} />
      </div>
    </main>
  </div>
{:else if app.error}
  <p class="error" role="alert">{app.error}</p>
{/if}

<style>
  #rest { position: absolute; opacity: 0; pointer-events: none; -webkit-user-select: text; user-select: text; }
  .window { display: grid; grid-template-columns: 196px minmax(0, 1fr); height: 100%; }
  /* The window buttons of macOS sit on the top of the sidebar. */
  aside { display: flex; flex-direction: column; justify-content: space-between; background: var(--panel); border-right: 1px solid var(--line); padding: 52px 12px 18px; }
  .tabs { display: grid; gap: 2px; }
  .tabs button { display: flex; align-items: center; gap: 10px; height: 34px; padding: 0 10px; border-radius: 8px; color: var(--muted); text-align: left; }
  .tabs button:hover { color: var(--ink); }
  .tabs [aria-selected='true'] { background: var(--raised); color: var(--ink); font-weight: 600; }
  .tabs [aria-selected='true'] :global(svg) { color: var(--accent-ink); }
  .lock { gap: 8px; height: 40px; border-radius: 10px; font-weight: 650; }
  main { display: flex; flex-direction: column; min-height: 0; }
  header { padding: 20px 24px 4px; }
  h1 { font-size: 20px; font-weight: 650; letter-spacing: -0.01em; }
  .pane { flex: 1; min-height: 0; overflow-y: auto; padding: 0 24px 24px; }
  .fixed { display: flex; flex-direction: column; overflow: hidden; }
  .error { color: var(--danger); margin-top: 12px; }
</style>
