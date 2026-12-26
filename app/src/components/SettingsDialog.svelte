<script lang="ts">
  import { api } from '../lib/api';
  import type { Settings } from '../lib/types';

  let { onclose, onsaved }: { onclose: () => void; onsaved: () => void } = $props();

  let dialog: HTMLDialogElement;
  let limit = $state<number | null>(null);
  let resetDay = $state<number | null>(1);
  let ready = $state(false);
  let error = $state('');

  $effect(() => {
    dialog.showModal();
    api.getSettings().then(
      (s: Settings) => {
        limit = s.limit_bytes ? s.limit_bytes / 1e9 : null;
        resetDay = s.reset_day;
        ready = true;
      },
      (e) => (error = `Could not read your settings: ${e}`),
    );
  });

  async function save(e: SubmitEvent) {
    e.preventDefault();
    try {
      await api.saveSettings({
        limit_bytes: limit ? Math.round(limit * 1e9) : null,
        reset_day: Math.min(28, Math.max(1, Math.round(resetDay ?? 1))),
      });
      onsaved();
    } catch (e) {
      error = `Could not save: ${e}`;
    }
  }
</script>

<dialog bind:this={dialog} {onclose} aria-labelledby="limit-title">
  <form onsubmit={save}>
    <h2 id="limit-title">Monthly limit</h2>
    <p class="quiet">Traflet shows how much is left and when you are likely to run out. It never blocks anything.</p>
    <label>
      <span>Data included each month</span>
      <span class="field"><input type="number" min="0" step="any" placeholder="No limit" bind:value={limit} disabled={!ready} /> GB</span>
    </label>
    <label>
      <span>Starts again on day <small class="quiet">1 to 28</small></span>
      <span class="field"><input type="number" min="1" max="28" step="1" required bind:value={resetDay} disabled={!ready} /></span>
    </label>
    {#if error}<p role="alert">{error}</p>{/if}
    <footer>
      {#if limit}<button type="button" class="btn" onclick={() => (limit = null)}>Remove limit</button>{/if}
      <span></span>
      <button type="button" class="btn" onclick={() => dialog.close()}>Cancel</button>
      <button class="btn solid" disabled={!ready}>Save</button>
    </footer>
  </form>
</dialog>

<style>
  dialog { width: 420px; max-width: calc(100vw - 32px); padding: 24px; border: 0; border-radius: 20px; background: var(--raised); color: var(--ink); box-shadow: var(--lift); }
  dialog::backdrop { background: rgb(8 15 30 / 0.45); }
  h2 { font: 700 21px/1.3 var(--display); margin-bottom: 4px; }
  label { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin-top: 18px; font-weight: 500; }
  small { font-weight: 400; margin-left: 4px; }
  .field { display: flex; align-items: center; gap: 8px; width: 140px; }
  input { width: 100%; min-width: 0; height: 38px; padding: 0 11px; border: 1px solid var(--line-strong); border-radius: 9px; background: var(--surface); user-select: text; }
  [role='alert'] { margin-top: 14px; }
  footer { display: flex; gap: 8px; margin-top: 26px; }
  footer span { flex: 1; }
</style>
