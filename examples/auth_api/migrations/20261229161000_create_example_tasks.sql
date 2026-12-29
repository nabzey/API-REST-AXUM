CREATE TABLE framework_axum_example_tasks (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES framework_axum_users(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    done BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);
