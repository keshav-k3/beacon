export default function Sparkline({ values, width = 96 }: { values: number[]; width?: number }) {
    if (values.length < 2) {
        return null;
    }

    const height = 28;
    const min = Math.min(...values);
    const max = Math.max(...values);
    const span = max - min || 1;
    const points = values
        .map((value, index) => {
            const x = (index / (values.length - 1)) * width;
            const y = height - ((value - min) / span) * (height - 4) - 2;

            return `${x},${y}`;
        })
        .join(' ');

    return (
        <svg
            width={width}
            height={height}
            viewBox={`0 0 ${width} ${height}`}
            aria-hidden="true"
            className="inline-block"
        >
            <polyline fill="none" stroke="currentColor" strokeWidth="1.5" points={points} />
        </svg>
    );
}
