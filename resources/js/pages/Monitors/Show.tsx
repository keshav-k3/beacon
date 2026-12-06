import { Link } from '@inertiajs/react';

import MonitorState from '@/components/MonitorState';
import Sparkline from '@/components/Sparkline';
import AppLayout from '@/layouts/AppLayout';

type Monitor = {
    id: number;
    name: string;
    url: string;
    interval: string;
    expected_status: number;
    state: string;
    last_status_code: number | null;
    last_response_ms: number | null;
};

type Incident = {
    id: number;
    resolved_at: string | null;
};

type Summary = {
    uptime_day: number | null;
    uptime_week: number | null;
    response_ms: number[];
};

function percent(value: number | null) {
    return value == null ? '—' : `${value}%`;
}

const intervalLabel: Record<string, string> = {
    one_minute: 'Every minute',
    five_minutes: 'Every 5 minutes',
    fifteen_minutes: 'Every 15 minutes',
    one_hour: 'Every hour',
};

export default function Show({
    monitor,
    summary,
    incidents,
}: {
    monitor: Monitor;
    summary: Summary;
    incidents: Incident[];
}) {
    return (
        <AppLayout>
            <Link href="/" className="text-sm text-muted hover:text-ink">
                Monitors
            </Link>

            <div className="mt-3 flex items-start justify-between gap-6">
                <div>
                    <p className="text-sm">
                        <MonitorState state={monitor.state} />
                    </p>
                    <h1 className="mt-2 font-serif text-4xl tracking-tight">{monitor.name}</h1>
                    <a
                        href={monitor.url}
                        className="mt-3 block text-muted underline decoration-line underline-offset-4"
                    >
                        {monitor.url}
                    </a>
                </div>
                <Link
                    href={`/monitors/${monitor.id}/edit`}
                    className="rounded-md border border-line px-4 py-2.5 text-sm hover:border-ink"
                >
                    Edit
                </Link>
            </div>

            <dl className="mt-10 grid max-w-xl grid-cols-2 gap-8 border-t border-line pt-8">
                <div>
                    <dt className="text-sm text-muted">Check interval</dt>
                    <dd className="mt-2">{intervalLabel[monitor.interval]}</dd>
                </div>
                <div>
                    <dt className="text-sm text-muted">Expected status</dt>
                    <dd className="mt-2">{monitor.expected_status}</dd>
                </div>
                <div>
                    <dt className="text-sm text-muted">Last status</dt>
                    <dd className="mt-2">{monitor.last_status_code ?? 'No response'}</dd>
                </div>
                <div>
                    <dt className="text-sm text-muted">Response time</dt>
                    <dd className="mt-2">
                        {monitor.last_response_ms == null ? 'No response' : `${monitor.last_response_ms} ms`}
                    </dd>
                </div>
            </dl>

            <section className="mt-12 max-w-xl">
                <h2 className="font-serif text-2xl tracking-tight">Uptime</h2>
                <dl className="mt-4 grid grid-cols-2 gap-8">
                    <div>
                        <dt className="text-sm text-muted">24 hours</dt>
                        <dd className="mt-2 text-2xl">{percent(summary.uptime_day)}</dd>
                    </div>
                    <div>
                        <dt className="text-sm text-muted">7 days</dt>
                        <dd className="mt-2 text-2xl">{percent(summary.uptime_week)}</dd>
                    </div>
                </dl>
                <div className="mt-6 text-ink">
                    <Sparkline values={summary.response_ms} width={320} />
                </div>
            </section>

            {incidents.length > 0 && (
                <section className="mt-12">
                    <h2 className="font-serif text-2xl tracking-tight">Incidents</h2>
                    <ul className="mt-4 divide-y divide-line border-y border-line">
                        {incidents.map((incident) => (
                            <li key={incident.id}>
                                <Link
                                    href={`/monitors/${monitor.id}/incidents/${incident.id}`}
                                    className="flex py-4 text-sm"
                                >
                                    <span className={incident.resolved_at ? 'text-muted' : 'text-down'}>
                                        {incident.resolved_at ? 'Resolved' : 'Open'}
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                </section>
            )}

            <Link
                href={`/monitors/${monitor.id}`}
                method="delete"
                as="button"
                className="mt-12 text-sm text-down underline decoration-down/30 underline-offset-4"
            >
                Delete monitor
            </Link>
        </AppLayout>
    );
}
