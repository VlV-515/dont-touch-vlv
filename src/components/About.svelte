<script lang="ts">
  import { ArrowUpRight, CircleUser, Code, Package, Scale } from '@lucide/svelte';
  import icon from '../../Support/AppIcon.png';
  import { actions, t } from '../lib/app.svelte';
  import type { State } from '../lib/types';

  const { state }: { state: State } = $props();
  const PAGES = [
    { page: 'project', text: 'projectOnGitHub', icon: Code },
    { page: 'sourceForge', text: 'sourceForge', icon: Package },
    { page: 'profile', text: 'githubProfile', icon: CircleUser },
    { page: 'license', text: 'mitLicense', icon: Scale },
  ] as const;
</script>

<div class="intro">
  <img src={icon} alt="" width="112" height="112" draggable="false" />
  <h2>{t('appName')}</h2>
  <p class="muted">{t('version')} {state.version} · {t('createdBy')}</p>
</div>

<div class="facts">
  <section class="card"><h3>{t('useCase')}</h3><p class="muted">{t('useCaseDetail')}</p></section>
  <section class="card"><h3>{t('privacy')}</h3><p class="muted">{t('privacyDetail')}</p></section>
</div>

<div class="card pages">
  {#each PAGES as { page, text, icon: Icon } (page)}
    <button class="line" onclick={() => void actions.open(page)}><Icon size={16} /><span>{t(text)}</span><ArrowUpRight size={15} /></button>
  {/each}
</div>

<p class="legal muted">{t('copyright')}</p>

<style>
  .intro { text-align: center; padding: 14px 0 22px; }
  .intro h2 { font-size: 22px; font-weight: 650; letter-spacing: -0.01em; margin: 8px 0 2px; }
  .facts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-bottom: 12px; }
  .facts section { padding: 13px 14px; }
  h3 { margin: 0 0 4px; font-size: 13px; font-weight: 600; }
  .pages { overflow: hidden; }
  .line { width: 100%; min-height: 42px; justify-content: flex-start; gap: 12px; text-align: left; }
  .line:hover { background: var(--raised); }
  .line span { flex: 1; }
  .line :global(svg) { color: var(--muted); }
  .legal { margin-top: 20px; font-size: 12px; text-align: center; }
</style>
