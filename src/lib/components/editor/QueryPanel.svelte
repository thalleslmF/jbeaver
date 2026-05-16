<script lang="ts">
  import TabsBar from './TabsBar.svelte';
  import SqlEditor from './SqlEditor.svelte';
  import ResultTable from './ResultTable.svelte';
  import { queryTabs, activeTabId, activeTab } from '$lib/stores';
  import { invoke } from '@tauri-apps/api/core';

  let tabs = $state<typeof queryTabs extends { subscribe: (run: (value: infer T) => void) => () => void } ? T : any[]>([]);
  let active = $state<any>(null);

  $effect(() => {
    tabs = $queryTabs;
    active = $activeTab;
  });

  async function executeQuery() {
    if (!active) return;
    const conn = active.connection;
    if (!conn) {
      // prompt user to select connection
      return;
    }

    activeTab.update(t => ({...t, loading: true, error: undefined}));

    try {
      const result = await invoke('execute_query', {
        connName: conn,
        sql: active.sql,
        limit: 1000,
        offset: null
      });
      activeTab.update(t => ({...t, result, loading: false}));
    } catch (e: any) {
      activeTab.update(t => ({...t, error: String(e), loading: false}));
    }
  }

  function updateSql(sql: string) {
    if (active) {
      activeTab.update(t => ({...t, sql}));
    }
  }
</script>

<div class="query-panel">
  <TabsBar />

  {#if active}
    <div class="editor-area">
      <SqlEditor value={active.sql} onUpdate={updateSql} onExecute={executeQuery} />
    </div>

    <div class="results-area">
      {#if active.loading}
        <div class="loading">Executing...</div>
      {:else if active.error}
        <div class="error">{active.error}</div>
      {:else if active.result}
        <ResultTable result={active.result} />
      {:else}
        <div class="placeholder">Press Ctrl+Enter to execute</div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .query-panel {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .editor-area {
    min-height: 200px;
    max-height: 50vh;
    border-bottom: 1px solid var(--border);
  }

  .results-area {
    flex: 1;
    overflow: auto;
  }

  .loading, .placeholder {
    padding: 2rem;
    text-align: center;
    color: var(--text-secondary);
  }

  .error {
    padding: 1rem;
    color: var(--error);
    background: rgba(239, 68, 68, 0.1);
    margin: 0.5rem;
    border-radius: 6px;
    font-family: monospace;
    font-size: 0.85rem;
  }
</style>
