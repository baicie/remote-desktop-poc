import { useCallback, useRef, useState } from 'react';
import type { ClientMessage, ServerMessage } from '@remote-desktop-poc/protocol';
import { CapturePanel } from './components/CapturePanel';
import { ConnectionPanel } from './components/ConnectionPanel';
import { StatsPanel } from './components/StatsPanel';

type ConnectionState = 'idle' | 'connecting' | 'connected' | 'error';

type CaptureResult =
  | Extract<ServerMessage, { type: 'display_list' | 'capture_saved' | 'capture_benchmark_result' }>
  | null;

export function App() {
  const wsRef = useRef<WebSocket | null>(null);
  const [url, setUrl] = useState('ws://127.0.0.1:7878');
  const [state, setState] = useState<ConnectionState>('idle');
  const [logs, setLogs] = useState<string[]>([]);
  const [lastMessage, setLastMessage] = useState<ServerMessage | null>(null);
  const [captureResult, setCaptureResult] = useState<CaptureResult>(null);

  const appendLog = useCallback((message: string) => {
    const time = new Date().toLocaleTimeString();
    setLogs((prev) => [`[${time}] ${message}`, ...prev].slice(0, 100));
  }, []);

  const send = useCallback(
    (message: ClientMessage) => {
      const ws = wsRef.current;
      if (!ws || ws.readyState !== WebSocket.OPEN) {
        appendLog('send skipped: websocket is not open');
        return;
      }
      ws.send(JSON.stringify(message));
    },
    [appendLog],
  );

  const connect = useCallback(() => {
    if (wsRef.current) {
      wsRef.current.close();
      wsRef.current = null;
    }
    setState('connecting');
    appendLog(`connecting to ${url}`);
    const ws = new WebSocket(url);
    wsRef.current = ws;
    ws.onopen = () => {
      setState('connected');
      appendLog('connected');
      send({
        type: 'client_hello',
        clientName: 'client-web',
        version: '0.0.1',
        timestamp: Date.now(),
      });
    };
    ws.onmessage = (event) => {
      if (typeof event.data !== 'string') {
        appendLog(`received binary message: ${event.data.byteLength} bytes`);
        return;
      }
      try {
        const message = JSON.parse(event.data) as ServerMessage;
        setLastMessage(message);
        appendLog(`received: ${message.type}`);
        if (
          message.type === 'display_list' ||
          message.type === 'capture_saved' ||
          message.type === 'capture_benchmark_result'
        ) {
          setCaptureResult(message);
        }
      } catch (error) {
        appendLog(`failed to parse message: ${String(error)}`);
      }
    };
    ws.onerror = () => {
      setState('error');
      appendLog('websocket error');
    };
    ws.onclose = (event) => {
      setState((prev) => (prev === 'error' ? prev : 'idle'));
      appendLog(`closed: code=${event.code}, reason=${event.reason || '-'}`);
    };
  }, [appendLog, send, url]);

  const disconnect = useCallback(() => {
    wsRef.current?.close();
    wsRef.current = null;
    setState('idle');
    appendLog('manual disconnect');
  }, [appendLog]);

  const ping = useCallback(() => {
    send({
      type: 'ping',
      timestamp: Date.now(),
    });
  }, [send]);

  const listDisplays = useCallback(() => {
    send({
      type: 'list_displays',
      timestamp: Date.now(),
    });
  }, [send]);

  const captureOnce = useCallback(() => {
    send({
      type: 'capture_once',
      timestamp: Date.now(),
    });
  }, [send]);

  const benchmark = useCallback(() => {
    send({
      type: 'capture_benchmark',
      durationMs: 10_000,
      targetFps: 30,
      timestamp: Date.now(),
    });
  }, [send]);

  return (
    <main className="app">
      <aside className="sidebar">
        <ConnectionPanel
          url={url}
          state={state}
          onUrlChange={setUrl}
          onConnect={connect}
          onDisconnect={disconnect}
          onPing={ping}
        />
        <CapturePanel
          connected={state === 'connected'}
          captureResult={captureResult}
          onListDisplays={listDisplays}
          onCaptureOnce={captureOnce}
          onBenchmark={benchmark}
        />
        <StatsPanel lastMessage={lastMessage} />
      </aside>
      <section className="workspace">
        <div className="card">
          <h1>remote-desktop-poc</h1>
          <p>
            Phase 1 adds screen capture benchmark — list displays, capture screenshots, and run
            performance benchmarks.
          </p>
        </div>
        <div className="log">{logs.length === 0 ? 'No logs yet.' : logs.join('\n')}</div>
      </section>
    </main>
  );
}
