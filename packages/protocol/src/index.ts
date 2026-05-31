export type ClientHelloMessage = {
  type: 'client_hello';
  clientName: string;
  version: string;
  timestamp: number;
};

export type PingMessage = {
  type: 'ping';
  timestamp: number;
};

export type StartPreviewMessage = {
  type: 'start_preview';
  timestamp: number;
};

export type StopPreviewMessage = {
  type: 'stop_preview';
  timestamp: number;
};

export type ListDisplaysMessage = {
  type: 'list_displays';
  timestamp: number;
};

export type CaptureOnceMessage = {
  type: 'capture_once';
  displayId?: number;
  outputDir?: string;
  timestamp: number;
};

export type CaptureBenchmarkMessage = {
  type: 'capture_benchmark';
  displayId?: number;
  durationMs: number;
  targetFps: number;
  timestamp: number;
};

export type ClientMessage =
  | ClientHelloMessage
  | PingMessage
  | StartPreviewMessage
  | StopPreviewMessage
  | ListDisplaysMessage
  | CaptureOnceMessage
  | CaptureBenchmarkMessage;

export type ServerHelloMessage = {
  type: 'server_hello';
  serverName: string;
  version: string;
  sessionId: string;
  timestamp: number;
};

export type PongMessage = {
  type: 'pong';
  timestamp: number;
  clientTimestamp: number;
};

export type ServerStatsMessage = {
  type: 'stats';
  uptimeMs: number;
  activeConnections: number;
  timestamp: number;
};

export type DisplayInfo = {
  id: number;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  scale_factor: number;
  primary: boolean;
};

export type DisplayListMessage = {
  type: 'display_list';
  displays: DisplayInfo[];
  timestamp: number;
};

export type CaptureOnceResult = {
  display_id: number;
  width: number;
  height: number;
  capture_ms: number;
  output_path: string;
  timestamp: number;
};

export type CaptureSavedMessage = {
  type: 'capture_saved';
  result: CaptureOnceResult;
  timestamp: number;
};

export type CaptureBenchmarkReport = {
  display_id: number;
  width: number;
  height: number;

  duration_ms: number;
  target_fps: number;

  frames: number;
  fps: number;

  avg_capture_ms: number;
  min_capture_ms: number;
  max_capture_ms: number;

  avg_frame_bytes: number;
  total_frame_bytes: number;

  started_at: number;
  ended_at: number;
};

export type CaptureBenchmarkResultMessage = {
  type: 'capture_benchmark_result';
  report: CaptureBenchmarkReport;
  timestamp: number;
};

export type ServerErrorMessage = {
  type: 'error';
  code: string;
  message: string;
  timestamp: number;
};

export type ServerMessage =
  | ServerHelloMessage
  | PongMessage
  | ServerStatsMessage
  | DisplayListMessage
  | CaptureSavedMessage
  | CaptureBenchmarkResultMessage
  | ServerErrorMessage;
