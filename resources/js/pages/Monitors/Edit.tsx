import { Link } from '@inertiajs/react';

import MonitorForm from '@/components/MonitorForm';
import AppLayout from '@/layouts/AppLayout';

type Monitor = {
    id: number;
    name: string;
    url: string;
    interval: string;
    expected_status: number;
};

export default function Edit({ monitor }: { monitor: Monitor }) {
    return (
        <AppLayout>
            <Link href={`/monitors/${monitor.id}`} className="text-sm text-muted hover:text-ink">
                {monitor.name}
            </Link>
            <h1 className="mt-3 font-serif text-4xl tracking-tight">Edit monitor</h1>
            <MonitorForm action={`/monitors/${monitor.id}`} method="put" monitor={monitor} submitLabel="Save changes" />
        </AppLayout>
    );
}
