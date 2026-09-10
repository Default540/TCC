CREATE TABLE IF NOT EXISTS client_subscription (
    client_id VARCHAR(255) PRIMARY KEY REFERENCES clients(id) ON DELETE CASCADE,
    starts_at TIMESTAMP WITH TIME ZONE NOT NULL,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (expires_at > starts_at AND expires_at > CURRENT_TIMESTAMP AND starts_at > CURRENT_TIMESTAMP)
);

CREATE INDEX IF NOT EXISTS idx_client_subscription_client_id ON client_subscription(client_id);
CREATE INDEX IF NOT EXISTS idx_client_subscription_client_created
    ON client_subscription(client_id, created_at DESC);