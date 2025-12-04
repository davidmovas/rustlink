id BIGSERIAL PRIMARY KEY
link_id BIGINT REFERENCES links(id)
ip_address INET
user_agent TEXT
referer TEXT
country VARCHAR(2)
clicked_at TIMESTAMPTZ DEFAULT NOW()