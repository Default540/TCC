CREATE TABLE IF NOT EXISTS subscription_abort (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    client_id VARCHAR(255) NOT NULL
        REFERENCES clients(id) ON DELETE CASCADE,
    abort_at TIMESTAMP WITH TIME ZONE NOT NULL,
    closed_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
    CHECK (closed_at IS NULL OR closed_at >= abort_at)
);