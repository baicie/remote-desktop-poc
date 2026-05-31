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

export type ClientMessage =
  | ClientHelloMessage
  | PingMessage
  | StartPreviewMessage
  | StopPreviewMessage;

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
  | ServerErrorMessage;
