<script lang="ts">
  import './app.css';
  import Sidebar from './lib/components/Sidebar.svelte';
  import QueryPanel from './lib/components/editor/QueryPanel.svelte';
  import ConnectionDialog from './lib/components/connection/ConnectionDialog.svelte';
  import { sidebarView, showConnectionDialog, addQueryTab, activeTabId, queryTabs } from '$lib/stores';
  import { onMount } from 'svelte';

  let view: string = $state('connections');
  let showDialog = $state(false);

  $effect(() => {
    view = $sidebarView;
  });

  $effect(() => {
    showDialog = $showConnectionDialog;
  });

  function handleNewQuery() {
    addQueryTab('');
  }

  function handleNewConnection() {
    showConnectionDialog.set(true);
  }
</script>

<div class="app-container">
  <Sidebar onNewQuery={handleNewQuery} onNewConnection={handleNewConnection} />
  
  <main class="main-content">
    {#if $queryTabs.length > 0}
      <QueryPanel />
    {:else}
      <div class="welcome">
        <div class="welcome-content">
          <h1>JBeaver</h1>
          <p>Universal Database Client</p>
          <div class="welcome-actions">
            <button class="btn btn-primary" onclick={handleNewConnection}>
              New Connection
            </button>
            <button class="btn btn-secondary" onclick={handleNewQuery}>
              New Query
            </button>
          </div>
          <div class="welcome-shortcuts">
            <span><kbd>Ctrl</kbd> + <kbd>N</kbd> New Connection</span>
            <span><kbd>Ctrl</kbd> + <kbd>Enter</kbd> Execute Query</span>
          </div>
        </div>
      </div>
    {/if}
  </main>
</div>

{#if showDialog}
  <ConnectionDialog />
{/if}

<style>
  .app-container {
    display: flex;
    height: 100vh;
    overflow: hidden;
  }

  .main-content {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--bg-primary);
  }

  .welcome {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
  }

  .welcome-content {
    text-align: center;
  }

  .welcome-content h1 {
    font-size: 2.5rem;
    font-weight: 700;
    color: var(--accent);
    margin-bottom: 0.5rem;
  }

  .welcome-content p {
    color: var(--text-secondary);
    margin-bottom: 2rem;
  }

  .welcome-actions {
    display: flex;
    gap: 1rem;
    justify-content: center;
    margin-bottom: 2rem;
  }

  .welcome-shortcuts {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    color: var(--text-secondary);
    font-size: 0.85rem;
  }

  .welcome-shortcuts kbd {
    background: var(--bg-tertiary);
    padding: 2px 6px;
    border-radius: 4px;
    font-family: monospace;
  }

  .btn {
    padding: 0.75rem 1.5rem;
    border: none;
    border-radius: 8px;
    font-size: 0.9rem;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
  }

  .btn-primary {
    background: var(--accent);
    color: white;
  }

  .btn-primary:hover {
    background: var(--accent-hover);
  }

  .btn-secondary {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .btn-secondary:hover {
    background: var(--border);
  }
</style>
