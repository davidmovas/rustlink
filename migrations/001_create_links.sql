CREATE TABLE IF NOT EXISTS links (
    id BIGSERIAL PRIMARY KEY,
    original_url TEXT NOT NULL,
    short_code VARCHAR(10) UNIQUE NOT NULL,
    custom_alias BOOLEAN DEFAULT false,
    clicks_count INTEGER DEFAULT 0,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    expires_at TIMESTAMPTZ,
    user_id INTEGER
);

CREATE INDEX idx_links_short_code ON links(short_code);
CREATE INDEX idx_links_expires_at ON links(expires_at);