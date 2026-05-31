import type { ServerMessage } from '@remote-desktop-poc/protocol';

type Props = {
  lastMessage: ServerMessage | null;
};

export function StatsPanel(props: Props) {
  return (
    <div className="card">
      <h2>Last Message</h2>
      <pre>{props.lastMessage ? JSON.stringify(props.lastMessage, null, 2) : 'No message'}</pre>
    </div>
  );
}
