import type { ServerMessage } from '@remote-desktop-poc/protocol';

type CaptureResult =
  | Extract<ServerMessage, { type: 'display_list' | 'capture_saved' | 'capture_benchmark_result' }>
  | null;

type Props = {
  connected: boolean;
  captureResult: CaptureResult;
  onListDisplays: () => void;
  onCaptureOnce: () => void;
  onBenchmark: () => void;
};

export function CapturePanel(props: Props) {
  const disabled = !props.connected;

  return (
    <div className="card">
      <h2>Capture</h2>

      <button className="button secondary" disabled={disabled} onClick={props.onListDisplays}>
        List Displays
      </button>

      <button className="button secondary" disabled={disabled} onClick={props.onCaptureOnce}>
        Capture Once
      </button>

      <button className="button secondary" disabled={disabled} onClick={props.onBenchmark}>
        Benchmark 10s / 30 FPS
      </button>

      {props.captureResult?.type === 'display_list' && (
        <pre>{JSON.stringify(props.captureResult.displays, null, 2)}</pre>
      )}

      {props.captureResult?.type === 'capture_saved' && (
        <pre>{JSON.stringify(props.captureResult.result, null, 2)}</pre>
      )}

      {props.captureResult?.type === 'capture_benchmark_result' && (
        <pre>{JSON.stringify(props.captureResult.report, null, 2)}</pre>
      )}
    </div>
  );
}
