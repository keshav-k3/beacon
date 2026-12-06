import { Form } from '@inertiajs/react';

import TextField from '@/components/TextField';

type MonitorFields = {
    name: string;
    url: string;
    interval: string;
    expected_status: number;
};

const intervals = [
    ['one_minute', 'Every minute'],
    ['five_minutes', 'Every 5 minutes'],
    ['fifteen_minutes', 'Every 15 minutes'],
    ['one_hour', 'Every hour'],
] as const;

type Errors = Record<string, string | undefined>;

export default function MonitorForm({
    action,
    method,
    monitor,
    submitLabel,
}: {
    action: string;
    method: 'post' | 'put';
    monitor?: MonitorFields;
    submitLabel: string;
}) {
    return (
        <Form action={action} method={method} className="mt-10 max-w-xl">
            {({ errors, processing }: { errors: Errors; processing: boolean }) => (
                <div className="space-y-6">
                    <TextField label="Name" name="name" error={errors.name} defaultValue={monitor?.name} />
                    <TextField label="URL" name="url" type="url" error={errors.url} defaultValue={monitor?.url} />

                    <label className="block">
                        <span className="text-sm text-muted">Check interval</span>
                        <select
                            name="interval"
                            defaultValue={monitor?.interval ?? 'five_minutes'}
                            className="mt-2 w-full rounded-md border border-line bg-white px-3 py-2.5 text-ink outline-none focus:border-ink"
                        >
                            {intervals.map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </select>
                        {errors.interval && <span className="mt-2 block text-sm text-down">{errors.interval}</span>}
                    </label>

                    <TextField
                        label="Expected status"
                        name="expected_status"
                        type="number"
                        error={errors.expected_status}
                        defaultValue={monitor ? String(monitor.expected_status) : '200'}
                    />

                    <button
                        type="submit"
                        disabled={processing}
                        className="rounded-md bg-ink px-4 py-2.5 text-sm text-paper disabled:opacity-60"
                    >
                        {submitLabel}
                    </button>
                </div>
            )}
        </Form>
    );
}
