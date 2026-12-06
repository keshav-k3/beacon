import MonitorState from '@/components/MonitorState';
import AppLayout from '@/layouts/AppLayout';

type Monitor = {
    id: number;
    name: string;
    state: string;
    uptime_day: number | null;
};

type Incident = {
    monitor_name: string;
};

function percent(value: number | null) {
    return value == null ? '—' : `${value}%`;
}

export default function Show({
    owner,
    monitors,
    incidents,
}: {
    owner: string;
    monitors: Monitor[];
    incidents: Incident[];
}) {
    return (
        <AppLayout>
            <p className="text-sm text-muted">Status</p>
            <h1 className="mt-2 font-serif text-4xl tracking-tight">{owner}</h1>

            {monitors.length === 0 ? (
                <p className="mt-10 text-muted">No monitors yet.</p>
            ) : (
                <ul className="mt-10 divide-y divide-line border-y border-line">
                    {monitors.map((monitor) => (
                        <li key={monitor.id} className="flex items-baseline justify-between gap-6 py-5">
                            <span className="text-lg">{monitor.name}</span>
                            <span className="shrink-0 text-right text-sm">
                                <MonitorState state={monitor.state} />
                                <span className="mt-1 block text-muted">{percent(monitor.uptime_day)} · 24h</span>
                            </span>
                        </li>
                    ))}
                </ul>
            )}

            {incidents.length > 0 && (
                <section className="mt-12">
                    <h2 className="font-serif text-2xl tracking-tight">Open incidents</h2>
                    <ul className="mt-4 divide-y divide-line border-y border-line">
                        {incidents.map((incident) => (
                            <li key={incident.monitor_name} className="py-4 text-sm text-down">
                                {incident.monitor_name}
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </AppLayout>
    );
}
