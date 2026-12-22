-- Videos about the places of the village. `video_links` is a JSON array: a
-- video's links are read and written whole, with it.
CREATE TABLE videos (
    id           BLOB PRIMARY KEY,
    title        TEXT NOT NULL,
    description  TEXT NOT NULL,
    image_url    TEXT NOT NULL,
    video_url    TEXT NOT NULL,
    latitude     REAL NOT NULL,
    longitude    REAL NOT NULL,
    download_url TEXT NOT NULL,
    post_url     TEXT NOT NULL,
    qr_code      TEXT UNIQUE,
    video_links  TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL
) STRICT;
CREATE INDEX videos_list ON videos (created_at, id);
