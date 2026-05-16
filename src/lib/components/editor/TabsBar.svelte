<script lang="ts">
  import { queryTabs, activeTabId, addQueryTab, removeQueryTab } from '$lib/stores';

  let tabs = $state<typeof queryTabs extends { subscribe: (run: (value: infer T) => void) => () => void } ? T : any[]>([]);
  let active = $state<string | null>(null);

  $effect(() => {
    tabs = $queryTabs;
    active = $activeTabId;
  });

  function selectTab(id: string) {
    activeTabId.set(id);
  }

  function closeTab(id: string, e: MouseEvent) {
    e.stopPropagation();
    removeQueryTab(id);
  }

  function newTab() {
    addQueryTab('');
  }
</script>

<div class="tab-bar">
  <div class="tabs">
    {#each tabs as tab}
      <button
        class="tab"
        class:active={tab.id === active}
        onclick={() => selectTab(tab.id)}
      >
        <span class="tab-title">{tab.title}</span>
        {#if tab.loading}
          <span class="tab-icon">⏳</span>
        {:else}
          <span class="tab-close" onclick={(e) => closeTab(tab.id, e)}>✕</span>
        {/if}
      </button>
    {/each}
  </div>
  <button class="new-tab" onclick={newTab}>+</button>
</div>

<style>
  .tab-bar {
    display: flex;
    align-items: center;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border);
    min-height: 36px;
  }

  .tabs {
    display: flex;
    flex: 1;
    overflow-x: auto;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    background: none;
    border: none;
    border-right: 1px solid var(--border);
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.8rem;
    white-space: nowrap;
    transition: all 0.15s;
  }

  .tab:hover {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .tab.active {
    background: var(--bg-primary);
    color: var(--text-primary);
    border-bottom: 2px solid var(--accent);
  }

  .tab-close {
    font-size: 0.7rem;
    padding: 1px 4px;
    border-radius: 3px;
    opacity: 0;
    transition: all 0.15s;
  }

  .tab:hover .tab-close {
    opacity: 1;
  }

  .tab-close:hover {
    background: var(--error);
    color: white;
  }

  .tab-icon {
    font-size: 0.75rem;
  }

  .new-tab {
    padding: 6px 12px;
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 1rem;
  }

  .new-tab:hover {
    color: var(--accent);
  }
</style>
