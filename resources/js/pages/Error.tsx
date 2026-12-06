interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="flex min-h-screen items-center justify-center bg-paper px-8 text-ink">
            <main className="flex items-center gap-4 text-muted">
                <span className="border-r border-line pr-4 font-serif text-3xl text-ink">{error.status}</span>
                <p>{error.message}</p>
            </main>
        </div>
    );
}
