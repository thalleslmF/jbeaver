# M5.1 — SSH Tunnel Manager

**Marco:** M5 — SSH Tunnel + Extras
**Dependências:** M1.5
**Status:** ❌ PENDENTE

## Objetivo

Túnel SSH usando russh/russh-keys. Forward de porta local para remota.

## Implementação

```rust
pub struct TunnelManager {
    tunnels: RwLock<HashMap<String, SshTunnel>>,
}
```

- Abrir túnel, forward porta
- Ciclo de vida (start/stop/restart)
- Suporta password e key-based auth

Config SSH integrada em ConnectionConfig.ssh_tunnel.

## Critério de Aceite

Conectar a PostgreSQL via SSH tunnel.

## Edge Cases

- SSH key com passphrase
- Conexão SSH interrompida (reconnect)
- Porta local conflitante