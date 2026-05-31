type Props = {
  url: string;
  state: 'idle' | 'connecting' | 'connected' | 'error';
  onUrlChange: (url: string) => void;
  onConnect: () => void;
  onDisconnect: () => void;
  onPing: () => void;
};

export function ConnectionPanel(props: Props) {
  const connected = props.state === 'connected';
  return (
    <div className="card">
      <h2>Connection</h2>
      <p className="status">
        <span className={`dot ${props.state}`} />
        {props.state}
      </p>
      <label>
        <p>Host WebSocket URL</p>
        <input
          className="input"
          value={props.url}
          onChange={(event) => props.onUrlChange(event.target.value)}
        />
      </label>
      {!connected ? (
        <button className="button" onClick={props.onConnect}>
          Connect
        </button>
      ) : (
        <>
          <button className="button" onClick={props.onPing}>
            Ping
          </button>
          <button className="button secondary" onClick={props.onDisconnect}>
            Disconnect
          </button>
        </>
      )}
    </div>
  );
}
