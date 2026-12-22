-- The general links, which belong to no video.
CREATE TABLE links (
    id          BLOB PRIMARY KEY,
    kind        TEXT NOT NULL,
    name        TEXT NOT NULL,
    icon        TEXT NOT NULL,
    href        TEXT NOT NULL,
    description TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
) STRICT;
CREATE INDEX links_list ON links (created_at, id);
