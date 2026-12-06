import { Link } from '@inertiajs/react';

import MonitorState from '@/components/MonitorState';
import AppLayout from '@/layouts/AppLayout';

type Monitor = {
    id: number;
    name: string;
    url: string;
    interval: string;
    state: string;
};

const intervalLabel: Record<string, string> = {
    one_minute: 'Every minute',
    five_minutes: 'Every 5 minutes',
    fifteen_minutes: 'Every 15 minutes',
    one_hour: 'Every hour',
};

export default function Index({ monitors }: { monitors: Monitor[] }) {
    return (
        <AppLayout>
            <div className="flex items-end justify-between gap-6">
                <h1 className="font-serif text-4xl tracking-tight">Monitors</h1>
                <Link href="/monitors/create" className="rounded-md bg-ink px-4 py-2.5 text-sm text-paper">
                    Add a monitor
                </Link>
            </div>

            {monitors.length === 0 ? (
                <p className="mt-10 text-muted">No monitors yet.</p>
            ) : (
                <ul className="mt-10 divide-y divide-line border-y border-line">
                    {monitors.map((monitor) => (
                        <li key={monitor.id}>
                            <Link
                                href={`/monitors/${monitor.id}`}
                                className="flex items-baseline justify-between gap-6 py-5"
                            >
                                <span>
                                    <span className="block text-lg">{monitor.name}</span>
                                    <span className="mt-1 block text-sm text-muted">{monitor.url}</span>
                                </span>
                                <span className="shrink-0 text-right text-sm">
                                    <MonitorState state={monitor.state} />
                                    <span className="mt-1 block text-muted">{intervalLabel[monitor.interval]}</span>
                                </span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
