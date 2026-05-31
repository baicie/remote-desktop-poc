# Protocol

## Phase 0

All Phase 0 messages are JSON text messages over WebSocket.

## Client -> Server

### client_hello

```json
{
  "type": "client_hello",
  "clientName": "client-web",
  "version": "0.0.1",
  "timestamp": 1730000000000
}
```

### ping

```json
{
  "type": "ping",
  "timestamp": 1730000000000
}
```

## Server -> Client

### server_hello

```json
{
  "type": "server_hello",
  "serverName": "host-agent",
  "version": "0.0.1",
  "sessionId": "uuid",
  "timestamp": 1730000000000
}
```

### pong

```json
{
  "type": "pong",
  "timestamp": 1730000000100,
  "clientTimestamp": 1730000000000
}
```

### stats

```json
{
  "type": "stats",
  "uptimeMs": 1000,
  "activeConnections": 1,
  "timestamp": 1730000000100
}
```
