import { Form, Link } from '@inertiajs/react';

import TextField from '@/components/TextField';
import AppLayout from '@/layouts/AppLayout';

type Errors = Record<string, string | undefined>;

export default function Edit({ status_slug }: { status_slug: string | null }) {
    return (
        <AppLayout>
            <h1 className="font-serif text-4xl tracking-tight">Status page</h1>
            <p className="mt-4 max-w-xl text-muted">
                Share a public page of your monitors. Leave the address blank to turn it off.
            </p>

            {status_slug && (
                <p className="mt-6">
                    <Link href={`/status/${status_slug}`} className="underline decoration-line underline-offset-4">
                        /status/{status_slug}
                    </Link>
                </p>
            )}

            <Form action="/status-page" method="put" className="mt-10 max-w-xl">
                {({ errors, processing }: { errors: Errors; processing: boolean }) => (
                    <div className="space-y-6">
                        <TextField
                            label="Address"
                            name="status_slug"
                            error={errors.status_slug}
                            defaultValue={status_slug ?? ''}
                        />
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-ink px-4 py-2.5 text-sm text-paper disabled:opacity-60"
                        >
                            Save
                        </button>
                    </div>
                )}
            </Form>
        </AppLayout>
    );
}
