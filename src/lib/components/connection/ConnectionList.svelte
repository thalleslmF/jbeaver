<script lang="ts">
  import { activeConnection, connections } from '$lib/stores';
  import { invoke } from '@tauri-apps/api/core';
  import type { ConnectionConfig } from '$lib/types';

  let { onNewConnection }: { onNewConnection: () => void } = $props();

  let connList = $state<ConnectionConfig[]>([]);

  $effect(() => {
    const map = $connections;
    connList = Array.from(map.values());
  });

  function selectConnection(name: string) {
    activeConnection.set(name);
  }

  async function disconnect(name: string, e: Event) {
    e.stopPropagation();
    try {
      await invoke('disconnect', { name });
      connections.update(m => {
        m.delete(name);
        return new Map(m);
      });
      if ($activeConnection === name) {
        activeConnection.set(null);
      }
    } catch (err) {
      console.error('Failed to disconnect:', err);
    }
  }
</script>

<div class="connection-list">
  <div class="list-header">
    <h3>Connections</h3>
  </div>

  {#if connList.length === 0}
    <div class="empty-state">
      <p>No connections yet</p>
      <button class="add-btn" onclick={onNewConnection}>
        + Add Connection
      </button>
    </div>
  {:else}
    <div class="connections">
      {#each connList as conn}
        <button
          class="conn-item"
          class:active={$activeConnection === conn.name}
          onclick={() => selectConnection(conn.name)}
        >
          <span class="conn-icon">
            {#if conn.kind === 'Postgres'}
              🐘
            {:else if conn.kind === 'MySQL'}
              🐬
            {:else}
              🗃️
            {/if}
          </span>
          <div class="conn-info">
            <span class="conn-name">{conn.name}</span>
            <span class="conn-detail">
              {conn.host ?? conn.file_path ?? 'local'}
            </span>
          </div>
          <button class="disconnect-btn" onclick={(e) => disconnect(conn.name, e)}>
            ✕
          </button>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .connection-list {
    padding: 0.5rem;
  }

  .list-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.5rem;
  }

  .list-header h3 {
    font-size: 0.9rem;
    color: var(--text-secondary);
  }

  .empty-state {
    padding: 1.5rem 1rem;
    text-align: center;
    color: var(--text-secondary);
    font-size: 0.85rem;
  }

  .add-btn {
    margin-top: 0.5rem;
    padding: 0.4rem 1rem;
    background: var(--accent);
    color: white;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 0.8rem;
  }

  .connections {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .conn-item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px;
    background: none;
    border: none;
    border-radius: 6px;
    color: var(--text-primary);
    cursor: pointer;
    width: 100%;
    text-align: left;
    transition: background 0.15s;
  }

  .conn-item:hover {
    background: var(--bg-tertiary);
  }

  .conn-item.active {
    background: var(--bg-tertiary);
    border-left: 3px solid var(--accent);
  }

  .conn-icon {
    font-size: 1.4rem;
  }

  .conn-info {
    flex: 1;
    display: flex;
    flex-direction: column;
  }

  .conn-name {
    font-weight: 500;
    font-size: 0.85rem;
  }

  .conn-detail {
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .disconnect-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.8rem;
    padding: 2px 6px;
    border-radius: 4px;
    opacity: 0;
    transition: all 0.15s;
  }

  .conn-item:hover .disconnect-btn {
    opacity: 1;
  }

  .disconnect-btn:hover {
    background: var(--error);
    color: white;
  }
</style>
