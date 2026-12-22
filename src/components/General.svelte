<script lang="ts">
  import { ArrowRight, CircleCheck, Eye, EyeOff, Hand, HandGrab, Keyboard, KeyboardOff, Lock, LockOpen, Power, PowerOff, TriangleAlert } from '@lucide/svelte';
  import { actions, t } from '../lib/app.svelte';
  import type { Language, State, Theme } from '../lib/types';
  import Segments from './Segments.svelte';
  import Switch from './Switch.svelte';

  const { state }: { state: State } = $props();
  const languages: { value: Language; text: string }[] = [
    { value: 'en', text: '🇺🇸 English' },
    { value: 'es', text: '🇲🇽 Español' },
  ];
  const themes: { value: Theme; text: string }[] = $derived([
    { value: 'dark', text: t('themeDark') },
    { value: 'light', text: t('themeLight') },
    { value: 'system', text: t('themeSystem') },
  ]);
  /** Unlocked and locked, like the SF Symbols of the menu bar. */
  const ICONS = [
    { value: 'eye', text: 'iconPairEye', pair: [EyeOff, Eye] },
    { value: 'lock', text: 'iconPairLock', pair: [LockOpen, Lock] },
    { value: 'keyboard', text: 'iconPairKeyboard', pair: [Keyboard, KeyboardOff] },
    { value: 'hand', text: 'iconPairHand', pair: [Hand, HandGrab] },
    { value: 'power', text: 'iconPairPower', pair: [Power, PowerOff] },
  ] as const;
</script>

<!-- Without this permission nothing works, so it goes first. -->
<section class={['card permission', { missing: !state.trusted }]}>
  {#if state.trusted}<CircleCheck size={20} />{:else}<TriangleAlert size={20} />{/if}
  <div>
    <p>{t(state.trusted ? 'accessibilityReady' : 'accessibilityMissing')}</p>
    {#if !state.trusted}<p class="hint">{t('accessibilityHint')}</p>{/if}
  </div>
  {#if !state.trusted}
    <button class="button primary" onclick={actions.requestAccessibility}>{t('requestAccessibility')}</button>
  {/if}
</section>

<section class="group">
  <h2>{t('appearance')}</h2>
  <div class="card">
    <div class="line">{t('language')}<Segments name="language" label={t('language')} value={state.language} options={languages} onselect={actions.language} /></div>
    <div class="line">{t('theme')}<Segments name="theme" label={t('theme')} value={state.theme} options={themes} onselect={actions.theme} /></div>
    <fieldset class="line icons">
      <legend>{t('menuBarIcon')}</legend>
      {#each ICONS as { value, text, pair: [Unlocked, Locked] } (value)}
        <label class="key" title={t(text)}>
          <input type="radio" name="icon" {value} aria-label={t(text)} checked={state.icon === value} onchange={() => void actions.icon(value)} />
          <Unlocked size={17} /><ArrowRight size={11} /><Locked size={17} />
        </label>
      {/each}
    </fieldset>
  </div>
</section>

<section class="group">
  <h2>{t('application')}</h2>
  <div class="card">
    <Switch key="showPreferencesOnLaunch" label={t('showPreferencesOnLaunch')} on={state.toggles.showPreferencesOnLaunch} />
    <Switch
      key="launchAtLogin"
      label={t('startAtLogin')}
      hint={state.toggles.launchAtLogin && state.loginItem === 'approval' ? t('loginApproval') : undefined}
      error={state.loginError ? t('loginItemError') : undefined}
      on={state.toggles.launchAtLogin}
    />
    <Switch key="keepMacAwake" label={t('keepMacAwake')} hint={t('keepMacAwakeDetail')} on={state.toggles.keepMacAwake} />
  </div>
</section>

<style>
  .permission { display: flex; align-items: center; gap: 12px; margin-top: 14px; padding: 12px 14px; }
  .permission > div { flex: 1; }
  .permission :global(svg) { color: var(--added); }
  .permission.missing { border-color: var(--accent); }
  .permission.missing :global(svg) { color: var(--accent-ink); }
  .icons { margin: 0; border-width: 1px 0 0; border-style: solid; border-color: var(--line); gap: 8px; padding-bottom: 14px; justify-content: flex-start; }
  /* A legend only sits in the row when it floats. */
  legend { float: left; flex: 1; padding: 0; }
  .icons .key { position: relative; gap: 4px; height: 34px; padding: 0 10px; color: var(--muted); }
  .icons .key:has(input:checked) { color: var(--on-accent); }
  .icons input { position: absolute; inset: 0; margin: 0; opacity: 0; }
  .icons .key:has(input:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
</style>
