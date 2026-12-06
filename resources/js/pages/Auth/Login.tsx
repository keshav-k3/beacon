import { Form, Link } from '@inertiajs/react';

import TextField from '@/components/TextField';
import AppLayout from '@/layouts/AppLayout';

type Errors = Record<string, string | undefined>;

export default function Login() {
    return (
        <AppLayout>
            <div className="mx-auto max-w-md">
                <h1 className="font-serif text-4xl tracking-tight">Log in</h1>

                <Form action="/login" method="post" className="mt-10">
                    {({ errors, processing }: { errors: Errors; processing: boolean }) => (
                        <div className="space-y-6">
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
                                autoComplete="current-password"
                                error={errors.password}
                            />

                            <label className="flex items-center gap-3 text-sm text-muted">
                                <input name="remember" type="checkbox" value="1" className="size-4 accent-ink" />
                                Remember me
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded-md bg-ink px-4 py-2.5 text-sm text-paper disabled:opacity-60"
                            >
                                Log in
                            </button>

                            <p className="text-sm text-muted">
                                New here?{' '}
                                <Link
                                    href="/register"
                                    className="text-ink underline decoration-line underline-offset-4"
                                >
                                    Create an account
                                </Link>
                            </p>
                        </div>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
