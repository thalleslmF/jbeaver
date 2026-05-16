<script lang="ts">
  import SchemaBrowser from './schema/SchemaBrowser.svelte';
  import ConnectionList from './connection/ConnectionList.svelte';
  import { sidebarView } from '$lib/stores';

  let { onNewQuery, onNewConnection }: { onNewQuery: () => void; onNewConnection: () => void } = $props();

  let view: string = $state($sidebarView);

  $effect(() => {
    view = $sidebarView;
  });

  function switchView(v: string) {
    sidebarView.set(v as 'connections' | 'schema');
  }
</script>

<aside class="sidebar">
  <div class="sidebar-header">
    <h2 class="logo">JBeaver</h2>
  </div>

  <div class="sidebar-tabs">
    <button
      class="sidebar-tab"
      class:active={view === 'schema'}
      onclick={() => switchView('schema')}
    >
      <span class="icon">📂</span>
      Schema
    </button>
    <button
      class="sidebar-tab"
      class:active={view === 'connections'}
      onclick={() => switchView('connections')}
    >
      <span class="icon">🔌</span>
      Connections
    </button>
  </div>

  <div class="sidebar-content">
    {#if view === 'schema'}
      <SchemaBrowser />
    {:else}
      <ConnectionList onNewConnection={onNewConnection} />
    {/if}
  </div>

  <div class="sidebar-footer">
    <button class="footer-btn" onclick={onNewQuery}>
      <span class="icon">📝</span> New Query
    </button>
    <button class="footer-btn" onclick={onNewConnection}>
      <span class="icon">➕</span> Connect
    </button>
  </div>
</aside>

<style>
  .sidebar {
    width: 280px;
    min-width: 280px;
    background: var(--bg-secondary);
    display: flex;
    flex-direction: column;
    border-right: 1px solid var(--border);
    height: 100vh;
  }

  .sidebar-header {
    padding: 1rem;
    border-bottom: 1px solid var(--border);
  }

  .logo {
    font-size: 1.2rem;
    color: var(--accent);
    font-weight: 700;
  }

  .sidebar-tabs {
    display: flex;
    border-bottom: 1px solid var(--border);
  }

  .sidebar-tab {
    flex: 1;
    padding: 0.6rem;
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.8rem;
    transition: all 0.2s;
  }

  .sidebar-tab:hover {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .sidebar-tab.active {
    color: var(--accent);
    border-bottom: 2px solid var(--accent);
  }

  .sidebar-content {
    flex: 1;
    overflow-y: auto;
  }

  .sidebar-footer {
    display: flex;
    border-top: 1px solid var(--border);
  }

  .footer-btn {
    flex: 1;
    padding: 0.75rem;
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.8rem;
    transition: all 0.2s;
  }

  .footer-btn:hover {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .icon {
    margin-right: 4px;
  }
</style>
