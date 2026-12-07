CREATE TABLE orders (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id      TEXT NOT NULL UNIQUE,
    instrument    TEXT NOT NULL,
    direction     TEXT NOT NULL,
    state         TEXT NOT NULL,
    amount        NUMERIC NOT NULL,
    filled_amount NUMERIC NOT NULL,
    average_price NUMERIC NOT NULL,
    executed_at   TIMESTAMPTZ NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);