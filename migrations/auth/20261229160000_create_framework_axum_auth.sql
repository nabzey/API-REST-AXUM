CREATE TABLE framework_axum_users (
    id UUID PRIMARY KEY,
    email TEXT NOT NULL CONSTRAINT framework_axum_users_email_key UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE framework_axum_refresh_tokens (
    token_hash TEXT PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES framework_axum_users(id) ON DELETE CASCADE,
    expires_at TIMESTAMPTZ NOT NULL
);
