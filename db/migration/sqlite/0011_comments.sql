-- What people say about a video. `name` and `text` are personal data: they
-- are nowhere else, not even in the outbox.
CREATE TABLE comments (
    id         BLOB PRIMARY KEY,
    video_id   BLOB NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    text       TEXT NOT NULL,
    state      TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
) STRICT;
CREATE INDEX comments_list ON comments (created_at, id);
CREATE INDEX comments_state ON comments (state, created_at, id);
CREATE INDEX comments_video ON comments (video_id, state, created_at, id);
