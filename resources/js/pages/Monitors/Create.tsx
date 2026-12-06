import { Link } from '@inertiajs/react';

import MonitorForm from '@/components/MonitorForm';
import AppLayout from '@/layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <Link href="/" className="text-sm text-muted hover:text-ink">
                Monitors
            </Link>
            <h1 className="mt-3 font-serif text-4xl tracking-tight">Add a monitor</h1>
            <MonitorForm action="/monitors" method="post" submitLabel="Add monitor" />
        </AppLayout>
    );
}
