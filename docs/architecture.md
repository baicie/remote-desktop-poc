# Architecture

## Phase 0 Architecture

```
┌──────────────────────────────┐
│        Client Web             │
│  React + Vite                 │
│                              │
│  ConnectionPanel              │
│  StatsPanel                   │
└───────────────┬──────────────┘
                │ WebSocket JSON
┌───────────────▼──────────────┐
│        Host Agent             │
│  Rust + Tokio                │
│                              │
│  WebSocket Server            │
│  Protocol Handler            │
│  Runtime Stats               │
└──────────────────────────────┘
```

## Future Architecture

```
Host Agent
  capture
  encode
  transport
  input injection

Client
  decode
  render
  input capture

Signal / Relay
  WebRTC signaling
  TURN / relay fallback
```
