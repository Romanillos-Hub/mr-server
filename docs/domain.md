# Domain

The mr-server's model: `videos`, `links` and `comments`, the product, and
`identity`, who may change them.

## Language

| code name | users' word (es) | meaning | context |
|---|---|---|---|
| Video | vídeo | A video about one place of the village: what it is, where it is on the map, its blog post and links of its own | videos |
| QrCode | código QR | The code printed on a place's panel. It belongs to one video, or to none yet | videos |
| post | entrada del blog | The page a panel leads to | videos |
| video link | enlace de un vídeo | A link that completes one video. It lives inside the video | videos |
| Link | enlace general | A link about the village that belongs to no video | links |
| kind | tipo | What a link leads to, in a word: `video`, `document`, `link`. The old API's `type` | links, videos |
| Comment | comentario | What someone says about a video, signed with a name | comments |
| send | enviar | Leave a comment, without an account; it waits for review | comments |
| pending / approved | pendiente / publicado | Waiting for review: only an admin knows it exists / everyone reads it | comments |
| approve / unapprove | publicar / retirar | Let everyone read it / hide it again | comments |
| Viewer | quien mira | Whoever reads, with or without an account | comments |
| old id | identificador antiguo | The 24 hexadecimal digits that the old API gave a video or a link | videos, links |
| Actor | persona que actúa | Whoever makes a request signed in: their user id and role | videos, links, comments |
| admin | administradora | Role that may change videos, links and comments, and review comments | identity, videos, links, comments |
| member | persona usuaria | Role of everyone else; also what an unknown role counts as | identity |
| User | persona usuaria | An account that can sign in | identity |

## Contexts

- **videos**: the places and their panels. Everyone reads, an admin writes.
- **links**: the general links. The light version: rules on each value, no
  events. What a link says (`LinkContent`) is also what a video's links say.
- **comments**: what people say about a video, and its review. It knows videos
  by id only.
- **identity** (copied from the hub-backend skill): accounts, roles, sign-in
  and sign-out (`/oauth/token`, `/oauth/revoke`), `GET /api/me`, and the
  first admin from `BOOTSTRAP_ADMIN_*`. A user's id is `user_...`. Other contexts never import it: they
  read the user id (`sub`) and role names from the access token.

## Aggregates

### Video (videos)

- Id: `vid_...`.
- Commands: `AddVideo` (client-chosen id), `EditVideo`, `DeleteVideo`.
- Rules (`features/anadir-un-video.feature`, `editar-un-video.feature`,
  `gestionar-los-enlaces-de-un-video.feature`):
  - title (120 characters), description (10 000), image, video, download and
    post addresses and a position are required; the QR code is not;
  - latitude from -90 to 90, longitude from -180 to 180;
  - an address is `http` or `https`;
  - a QR code is 1 to 100 unaccented letters, digits, `-` or `_`, and no two
    videos have the same one (`video-qr-code-taken`; a unique index decides);
  - no two links of a video go to the same address (`video-link-repeated`);
  - editing without changing anything records nothing and keeps `updated_at`.
- Events: `VideoAdded`, `VideoEdited`, `VideoDeleted` (wire names
  `videos.*`). Nothing reacts to them yet.
- Access: anyone reads. Writing needs an admin: anyone else gets
  `admins-only` (403), whether or not the video exists.
- Deleting is final and takes its links and its comments with it, in the same
  transaction, so no comment is readable for a moment longer.

### Link (links)

- Id: `link_...`.
- Commands: `AddLink`, `EditLink`, `DeleteLink`. No events.
- Rules (`features/gestionar-los-enlaces-generales.feature`): kind (50
  characters), name (120), icon (2 048: an image's address or an icon's name)
  and address are required; the description (500) is not.
- Access: as videos.

### Comment (comments)

- Id: `cmt_...`.
- Commands: `SendComment` (no `Actor`: nobody signs in), `ApproveComment`,
  `UnapproveComment`, `DeleteComment`.
- States: pending ⇄ approved. It always starts pending; no request can say
  otherwise, not even an admin's.
- Rules (`features/enviar-un-comentario-sin-cuenta.feature`,
  `frenar-los-comentarios-abusivos.feature`):
  - name of 1 to 50 characters and text of 1 to 1 000, after trimming. It is
    text: markup is kept as it was written and means nothing. Control
    characters are dropped (line breaks stay in the text) and a tab is a
    space. One made only of characters nobody sees (U+200B, U+3164...) is
    empty. Titles, names and descriptions of videos and links are read the
    same way (`domain/src/written_text.rs`);
  - the video exists (`comment-video-unknown`), checked in the
    transaction that stores the comment, so none outlives a video deleted at
    that moment;
  - approving an approved one, or unapproving a pending one, changes nothing
    and records nothing;
  - from one address, at most 3 sent at once, then one more every 3 minutes
    (`PUBLIC_WRITE_RATE_LIMIT_*`).
- Events: `CommentSent`, `CommentApproved`, `CommentUnapproved`,
  `CommentDeleted` (wire names `comments.*`). They carry ids only: the name
  and the text are personal data, and must go when the comment goes.
- Access (`can_view`): approved, anyone; pending, an admin. To anyone else a
  pending one is `comment-not-found`, and no list or filter shows it. Changing
  or deleting one needs an admin; anyone else gets `admins-only` (403) before
  it is looked for, so the answer does not say whether it exists.
- Known gap: sending a comment with the id of an existing one answers
  `comment-already-exists`, also if that one is pending. Ids are UUIDs, so
  guessing one is not practical.

### Permanent addresses

Outside `/api`, because they are printed on panels or were already shared
(`port/src/http/permanent_address.rs`). `GET` only; every redirect is a 307
that nobody may store, so a panel follows its video's post when it changes. A
panel always leads somewhere: if the database fails or takes more than 2.5
seconds, to the blog, with the failure in the log. A slash behind a panel's
address changes nothing.

| address | answer |
|---|---|
| `/siempre-abierto/video/qr/<code>` | the video's post; an unknown code, `https://blog.romanillos.net` |
| `/siempre-abierto/app/qr/47244846-5012-4e30-9fd7-e700b5c20df5` | the app in Google Play; any other code, 404 |
| `/.well-known/assetlinks.json` | the declaration Android knows the app by |
| `/video`, `/link` | `/api/videos`, `/api/links` |
| `/video/<old id or QR code>`, `/link/<old id>` | the item under `/api`; 404 if there is none |
| `/videos`, `/links` | 404: they never existed |

**Old ids are not stored.** An item brought from the old API gets the UUID v5
of its old address, in the standard URL namespace:
`uuid5(NAMESPACE_URL, "https://api.romanillos.net/video/<old id>")`, and
`.../link/<old id>` for a link (`VideoId::from_old_id`, `LinkId::from_old_id`).
The redirect does the same sum and looks for that id, so there is no column
and no attribute that only the import would use, and importing twice cannot
make two. The host in the name is part of the formula and never changes, even
if the server moves.

## Policies

None yet: nothing reacts to an event. The events are stored in the outbox with
their change, so a policy added later (`crates/port/src/event/`) finds them.

## Read models

- Videos and links: `list_videos`, `list_links`, in the order they were added
  (or the other way round), a page at a time; `get_video`, `get_link`.
- `follow_video_qr(code)`, `follow_old_video_address(text)`,
  `follow_old_link_address(text)`: where a permanent address leads.
- Comments: `list_comments(viewer)`, oldest first, of one video or in one state
  if asked; filters narrow what the viewer may see and never widen it. With
  `include=video`, their videos in one more query. `get_comment(id, viewer)`.
