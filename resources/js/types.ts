export type User = {
    id: number;
    name: string;
    email: string;
};

export type PageProps = {
    name: string;
    auth: {
        user: User | null;
    };
    status?: string | null;
};
