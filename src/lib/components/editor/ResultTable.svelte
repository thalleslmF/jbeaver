<script lang="ts">
  import type { QueryResult } from '$lib/types';

  let { result }: { result: QueryResult } = $props();

  let sortColumn = $state<number | null>(null);
  let sortAsc = $state(true);

  function handleSort(colIdx: number) {
    if (sortColumn === colIdx) {
      sortAsc = !sortAsc;
    } else {
      sortColumn = colIdx;
      sortAsc = true;
    }
  }

  function formatCell(val: any): string {
    if (val === null || val === undefined) return 'NULL';
    if (typeof val === 'object') return JSON.stringify(val);
    return String(val);
  }

  function isNull(val: any): boolean {
    return val === null || val === undefined;
  }
</script>

<div class="result-table">
  <div class="result-info">
    <span class="row-count">{result.row_count} rows</span>
    <span class="duration">{result.duration_ms}ms</span>
    {#if result.truncated}
      <span class="truncated-note">(truncated)</span>
    {/if}
  </div>

  <div class="table-wrapper">
    <table>
      <thead>
        <tr>
          <th class="row-num">#</th>
          {#each result.columns as col, i}
            <th class="col-header" class:sortable={true} onclick={() => handleSort(i)}>
              <div class="col-name">
                <span>{col.name}</span>
                {#if sortColumn === i}
                  <span class="sort-indicator">{sortAsc ? '▲' : '▼'}</span>
                {/if}
              </div>
              <div class="col-type">{col.data_type}</div>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each result.rows as row, rowIdx}
          <tr class:even={rowIdx % 2 === 0}>
            <td class="row-num">{rowIdx + 1}</td>
            {#each row as cell, colIdx}
              <td class="cell" class:null-cell={isNull(cell)}>
                {formatCell(cell)}
              </td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  .result-table {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  .result-info {
    padding: 0.5rem 1rem;
    font-size: 0.8rem;
    color: var(--text-secondary);
    display: flex;
    gap: 1rem;
    border-bottom: 1px solid var(--border);
  }

  .truncated-note {
    color: var(--warning);
  }

  .table-wrapper {
    overflow: auto;
    flex: 1;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.85rem;
  }

  thead {
    position: sticky;
    top: 0;
    z-index: 1;
  }

  th {
    background: var(--bg-tertiary);
    padding: 6px 10px;
    text-align: left;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }

  th.sortable {
    cursor: pointer;
    user-select: none;
  }

  th.sortable:hover {
    background: var(--bg-secondary);
  }

  .col-name {
    display: flex;
    align-items: center;
    gap: 4px;
    font-weight: 600;
    color: var(--accent);
  }

  .col-type {
    font-size: 0.7rem;
    color: var(--text-secondary);
    font-weight: 400;
    margin-top: 1px;
  }

  .sort-indicator {
    font-size: 0.6rem;
  }

  .row-num {
    color: var(--text-secondary);
    font-size: 0.75rem;
    padding: 4px 8px;
    text-align: right;
    border-right: 1px solid var(--border);
    background: var(--bg-secondary);
    position: sticky;
    left: 0;
    z-index: 0;
    min-width: 40px;
  }

  td {
    padding: 4px 10px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  tr.even td {
    background: rgba(255,255,255,0.02);
  }

  tr:hover td {
    background: rgba(99, 102, 241, 0.08);
  }

  .null-cell {
    color: var(--text-secondary);
    font-style: italic;
    opacity: 0.5;
  }
</style>
