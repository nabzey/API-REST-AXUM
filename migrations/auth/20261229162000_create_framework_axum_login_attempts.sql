CREATE TABLE framework_axum_login_attempts (
    email_hash TEXT PRIMARY KEY,
    attempts INTEGER NOT NULL,
    window_started_at TIMESTAMPTZ NOT NULL
);
