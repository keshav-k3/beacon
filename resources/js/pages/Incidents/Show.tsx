import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';

type Monitor = {
    id: number;
    name: string;
    url: string;
};

type Incident = {
    resolved_at: string | null;
};

export default function Show({ monitor, incident }: { monitor: Monitor; incident: Incident }) {
    const open = incident.resolved_at == null;

    return (
        <AppLayout>
            <Link href={`/monitors/${monitor.id}`} className="text-sm text-muted hover:text-ink">
                {monitor.name}
            </Link>
            <p className={`mt-3 text-sm ${open ? 'text-down' : 'text-up'}`}>{open ? 'Open' : 'Resolved'}</p>
            <h1 className="mt-2 font-serif text-4xl tracking-tight">
                {open ? 'Monitor is down' : 'Monitor recovered'}
            </h1>
            <p className="mt-6 max-w-xl text-muted">
                {open
                    ? `${monitor.url} stopped returning the expected response.`
                    : `${monitor.url} is returning the expected response again.`}
            </p>
        </AppLayout>
    );
}
