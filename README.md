# remote-desktop-poc

A technical proof of concept for a remote desktop pipeline.

## Goal

Validate the core remote desktop chain:

```
screen capture
  -> encode
  -> transport
  -> render
  -> input return
  -> input injection
```

## Phase 0

Phase 0 only validates:

- workspace bootstrap
- Web Client bootstrap
- Host Agent bootstrap
- WebSocket connection
- protocol handshake
- runtime stats

It does not implement screen capture yet.

## Development

Install dependencies:

```bash
pnpm install
```

Run Web Client:

```bash
pnpm dev
```

Run Host Agent:

```bash
pnpm host:dev
```

Open:

http://localhost:5173

Default Host Agent WebSocket URL:

ws://127.0.0.1:7878

## Roadmap

- Phase 0: bootstrap
- Phase 1: screen capture benchmark
- Phase 2: WebSocket + JPEG preview
- Phase 3: input control
- Phase 4: benchmark panel
- Phase 5: WebRTC transport
- Phase 6: H.264 / hardware encoding
