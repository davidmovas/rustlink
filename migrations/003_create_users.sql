CREATE TABLE IF NOT EXISTS users (
    id SERIAL PRIMARY KEY,
    email VARCHAR(255) UNIQUE NOT NULL,
    api_key VARCHAR(64) UNIQUE NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_users_api_key ON users(api_key);

-- Добавляем foreign key для links.user_id
ALTER TABLE links
    ADD CONSTRAINT fk_links_user
        FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE SET NULL;