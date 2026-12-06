import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { PageProps } from '@/types';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { auth } = usePage<PageProps>().props;

    return (
        <div className="min-h-screen bg-paper text-ink">
            <header className="border-b border-line">
                <div className="mx-auto flex max-w-5xl items-center justify-between px-8 py-5">
                    <Link href="/" className="font-serif text-2xl tracking-tight">
                        Beacon
                    </Link>

                    {auth.user ? (
                        <div className="flex items-center gap-6 text-sm text-muted">
                            <Link href="/status-page" className="hover:text-ink">
                                Status page
                            </Link>
                            <span>{auth.user.name}</span>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="text-ink underline decoration-line underline-offset-4 hover:decoration-ink"
                            >
                                Log out
                            </Link>
                        </div>
                    ) : (
                        <nav className="flex items-center gap-6 text-sm">
                            <Link href="/login" className="text-muted hover:text-ink">
                                Log in
                            </Link>
                            <Link href="/register" className="text-ink underline decoration-line underline-offset-4">
                                Create an account
                            </Link>
                        </nav>
                    )}
                </div>
            </header>

            <main className="mx-auto max-w-5xl px-8 py-12">{children}</main>
        </div>
    );
}
