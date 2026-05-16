# M5.2 — Data Compare

**Marco:** M5 — SSH Tunnel + Extras
**Dependências:** M3
**Status:** ❌ PENDENTE

## Objetivo

Diff lado a lado entre duas queries/resultados. Linhas added/removed/modified com cores.

## Implementação

Frontend: componente diff com split view, color coding (green=added, red=removed, yellow=modified).

Comparação baseada em hash da linha ou chave primária.

## Critério de Aceite

Comparar SELECT de duas conexões e destacar diferenças.

## Edge Cases

- Conjuntos de tamanhos diferentes
- Sem PK definida (comparação linha a linha)