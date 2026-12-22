<script lang="ts">
  import { Minus, Play, Plus, RotateCcw, X } from '@lucide/svelte';
  import { actions, leaveField, t } from '../lib/app.svelte';
  import { spoken, type TextKey } from '../lib/logic';
  import type { Sound, State } from '../lib/types';
  import Segments from './Segments.svelte';
  import Switch from './Switch.svelte';

  const { state: app }: { state: State } = $props();
  let code = $state('');
  let repeated = $state('');
  let message = $state<TextKey | null>(null);

  const sounds: { value: Sound; text: string }[] = $derived([
    { value: 'none', text: t('soundNone') },
    { value: 'softChime', text: t('soundSoftChime') },
    { value: 'alert', text: t('soundAlert') },
  ]);
  const events = $derived([
    { unlock: false, text: t('lockSound'), sound: app.lockSound },
    { unlock: true, text: t('unlockSound'), sound: app.unlockSound },
  ]);

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (code !== repeated) return void (message = 'passcodeMismatch');
    if (!(await actions.passcode(code))) return void (message = 'passcodeInvalid');
    code = repeated = '';
    message = 'passcodeSaved';
    leaveField();
  }

  function record() {
    leaveField();
    void actions.record(!app.recording);
  }
</script>

<section class="group">
  <h2>{t('passcode')}</h2>
  <form class="card code" onsubmit={save}>
    <label>{t('newPasscode')}<input type="password" autocomplete="new-password" bind:value={code} oninput={() => (message = null)} /></label>
    <label>{t('confirmPasscode')}<input type="password" autocomplete="new-password" bind:value={repeated} oninput={() => (message = null)} /></label>
    <p class="hint">{t('passcodeHelp')}</p>
    <div class="save">
      <span role="status" class={message === 'passcodeSaved' ? 'good' : 'bad'}>{message ? t(message) : ''}</span>
      <button class="button primary" disabled={!code || !repeated}>{t('savePasscode')}</button>
    </div>
  </form>
</section>

<section class="group">
  <h2>{t('globalHotKey')}</h2>
  <div class="card">
    <div class="line shortcut">
      {#if app.recording}
        <span class="listening" role="status"><i></i>{t('recording')}</span>
      {:else if app.shortcut.length}
        <span class="keys" role="img" aria-label={spoken(app.shortcut)}>{#each app.shortcut as key, index (index)}<kbd class="key">{key}</kbd>{/each}</span>
      {:else}
        <span class="muted">{t('notSet')}</span>
      {/if}
      <span class="buttons">
        <button class="button record" onclick={record}>{t(app.recording ? 'cancel' : 'record')}</button>
        <button class="icon-button" aria-label={t('restoreDefaultShortcut')} title={t('restoreDefaultShortcut')} disabled={app.recording} onclick={actions.restoreShortcut}><RotateCcw size={15} /></button>
        <button class="icon-button" aria-label={t('clearShortcut')} title={t('clearShortcut')} disabled={!app.shortcut.length || app.recording} onclick={actions.clearShortcut}><X size={16} /></button>
      </span>
    </div>
    {#if app.shortcutTaken}<p class="note bad" role="alert">{t('shortcutTaken')}</p>{/if}
    {#if app.recording}<p class="note hint">{t('recordingHint')}</p>{/if}
  </div>
</section>

<section class="group">
  <h2>{t('automaticIdleLock')}</h2>
  <div class="card">
    <Switch key="idleLockEnabled" label={t('automaticIdleLock')} on={app.toggles.idleLockEnabled} />
    <div class="line">
      {t('lockAfterMinutes')}
      <span class="stepper" role="group" aria-label={t('lockAfterMinutes')}>
        <button class="icon-button" aria-label="−1" disabled={!app.toggles.idleLockEnabled || app.idleMinutes <= 1} onclick={() => void actions.idleMinutes(app.idleMinutes - 1)}><Minus size={15} /></button>
        <output>{app.idleMinutes} {t('minutes')}</output>
        <button class="icon-button" aria-label="+1" disabled={!app.toggles.idleLockEnabled || app.idleMinutes >= 60} onclick={() => void actions.idleMinutes(app.idleMinutes + 1)}><Plus size={15} /></button>
      </span>
    </div>
  </div>
</section>

<section class="group">
  <h2>{t('sounds')}</h2>
  <div class="card">
    {#each events as { unlock, text, sound } (unlock)}
      <div class="line">
        <span class="grow">{text}</span>
        <Segments name="sound-{unlock}" label={text} value={sound} options={sounds} onselect={(value) => void actions.sound(unlock, value)} />
        <button class="icon-button" aria-label="{t('playSound')}: {text}" title={t('playSound')} disabled={sound === 'none'} onclick={() => void actions.playSound(sound)}><Play size={15} /></button>
      </div>
    {/each}
  </div>
</section>

<style>
  .code { display: grid; grid-template-columns: 1fr 1fr; gap: 12px 14px; padding: 14px; }
  .code label { display: grid; gap: 6px; font-weight: 500; }
  .code input { height: 32px; padding: 0 10px; border: 1px solid var(--line); border-radius: 7px; background: var(--bg); letter-spacing: 0.12em; }
  .code .hint, .save { grid-column: 1 / -1; margin: 0; }
  .save { display: flex; align-items: center; justify-content: space-between; min-height: 28px; }
  .good { color: var(--added); }
  .bad { color: var(--danger); }
  .shortcut { min-height: 60px; }
  .keys { display: flex; gap: 6px; }
  kbd { min-width: 34px; height: 32px; padding: 0 9px; font: 500 15px/1 -apple-system, system-ui, sans-serif; }
  .buttons { display: flex; align-items: center; gap: 4px; }
  .record { width: 84px; margin-right: 4px; }
  .listening { display: flex; align-items: center; gap: 8px; color: var(--accent-ink); font-weight: 600; }
  .listening i { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); }
  .note { margin: 0; padding: 0 14px 12px; }
  .stepper { display: flex; align-items: center; gap: 4px; }
  output { min-width: 84px; text-align: center; font-variant-numeric: tabular-nums; }
  .grow { flex: 1; }
  @media (prefers-reduced-motion: no-preference) {
    .listening i { animation: pulse 1.1s ease-in-out infinite alternate; }
    @keyframes pulse { to { opacity: 0.3; } }
  }
</style>
