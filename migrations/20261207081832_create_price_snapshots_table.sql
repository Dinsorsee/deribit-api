CREATE TABLE price_snapshots (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pair        TEXT NOT NULL,
    price       NUMERIC NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);