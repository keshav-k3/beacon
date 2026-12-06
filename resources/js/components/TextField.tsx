export default function TextField({
    label,
    name,
    type = 'text',
    error,
    autoComplete,
}: {
    label: string;
    name: string;
    type?: string;
    error?: string;
    autoComplete?: string;
}) {
    return (
        <label className="block">
            <span className="text-sm text-muted">{label}</span>
            <input
                name={name}
                type={type}
                autoComplete={autoComplete}
                className="mt-2 w-full rounded-md border border-line bg-white px-3 py-2.5 text-ink outline-none focus:border-ink"
            />
            {error && <span className="mt-2 block text-sm text-down">{error}</span>}
        </label>
    );
}
