import { Form, Link } from '@inertiajs/react';

import TextField from '@/components/TextField';
import AppLayout from '@/layouts/AppLayout';

type Errors = Record<string, string | undefined>;

export default function Register() {
    return (
        <AppLayout>
            <div className="mx-auto max-w-md">
                <h1 className="font-serif text-4xl tracking-tight">Create an account</h1>

                <Form action="/register" method="post" className="mt-10">
                    {({ errors, processing }: { errors: Errors; processing: boolean }) => (
                        <div className="space-y-6">
                            <TextField label="Name" name="name" autoComplete="name" error={errors.name} />
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                autoComplete="email"
                                error={errors.email}
                            />
                            <TextField
                                label="Password"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            <TextField
                                label="Confirm password"
                                name="password_confirmation"
                                type="password"
                                autoComplete="new-password"
                                error={errors.password_confirmation}
                            />

                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-md bg-ink px-4 py-2.5 text-sm text-paper disabled:opacity-60"
                            >
                                Create account
                            </button>

                            <p className="text-sm text-muted">
                                Already have an account?{' '}
                                <Link href="/login" className="text-ink underline decoration-line underline-offset-4">
                                    Log in
                                </Link>
                            </p>
                        </div>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
