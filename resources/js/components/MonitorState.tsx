const labels: Record<string, string> = {
    pending: 'Pending',
    up: 'Up',
    down: 'Down',
};

export default function MonitorState({ state }: { state: string }) {
    const color = state === 'up' ? 'text-up' : state === 'down' ? 'text-down' : 'text-muted';

    return <span className={color}>{labels[state] ?? state}</span>;
}
