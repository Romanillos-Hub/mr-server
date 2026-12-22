# Domain

The mr-server's model: `videos`, `links` and `comments`, the product. `notes`,
`files`, `organizations` and `activities` are the template's examples and are
going to be removed; nothing of the product uses them.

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
| Note | nota | A title and a text that one person writes for themselves | notes |
| owner | quien la escribió | The person who wrote the note; the only one, besides admins, who can see it | notes |
| write | escribir | Create a note | notes |
| edit | editar | Change a note's title, its text or both | notes |
| delete | borrar | Remove a note for good | notes |
| Actor | persona que actúa | Whoever makes the request: their user id and role | notes |
| admin | administradora | Role that may see and change every note | identity, notes |
| member | persona usuaria | Role of everyone else; also what an unknown role counts as | identity, notes |
| User | persona usuaria | An account that can sign in | identity |
| File | archivo | Bytes one person uploaded, with a name, a type decided from the bytes, and a size | files |
| upload | subir | Create a file | files |
| replace | sustituir | Put new bytes (and their name) in place of a file's, keeping its id | files |
| Organization | organización | A group of people that keeps its own things apart from everyone else's | organizations |
| Membership | miembro | One person's place in one organization, with a role there | organizations |
| manager | gestora | Member who may change the organization, its members and its activities. A role in one organization, not `admin` | organizations, activities |
| Member | miembro que actúa | Whoever makes the request, inside one organization: what `Actor` is for the installation | organizations, activities |
| Activity | actividad | Something an organization plans, at a time, with a number of places | activities |
| plan / publish / cancel | preparar / publicar / cancelar | Make a draft / let people sign up / call it off, with a reason, for good | activities |
| leader | responsable | The member to ask about an activity, or nobody | activities |
| SignUp | inscripción | One member's place in one activity | activities |
| participant | participante | The membership that signed up | activities |
| link | enlace | A signed address that lets the browser view or download one file for five minutes | files |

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
- **notes**: the example. Knows the roles `admin` and `member`; any other
  role name grants nothing.
- **files**: the second example, for uploads. Same roles and access rule as
  notes. Holds the facts in the database and the bytes in file storage
  (`app::storage`, implemented in `adapter::storage`: S3-compatible, or `./data/files`).
- **organizations**: who belongs to what, and as what. It asks identity one
  thing through a port: who has this email.
- **activities**: what an organization plans and who signs up. It knows
  organizations by `Member` and by id, and hears from them through an event.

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
    characters are dropped (line breaks stay in the text);
  - the video exists (`comment-video-unknown`), checked in the
    transaction that stores the comment, so none outlives a video deleted at
    that moment;
  - approving an approved one, or unapproving a pending one, changes nothing
    and records nothing;
  - at most 5 sent per minute from one address
    (`PUBLIC_WRITE_RATE_LIMIT_PER_MINUTE`). It is a bucket that refills one
    every 12 seconds, so someone who spreads them out can send a few more.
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
that nobody may store, so a panel follows its video's post when it changes.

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

### Note (notes)

- Id: `note_...` (every id is a prefix and a shortuuid; stored as a UUID).
- Commands: `WriteNote` (client-chosen id), `EditNote`, `DeleteNote`.
- Rules (`features/notes.feature`):
  - the title is required and has at most 120 characters, after trimming;
  - the text has at most 10 000 characters (may be empty);
  - an id is used once: writing it again is refused (`note-already-exists`);
  - editing without changing anything records nothing and keeps
    `updated_at`.
- Events: `NoteWritten`, `NoteEdited`, `NoteDeleted` (wire names
  `notes.NoteWritten`...), stored in the outbox in the same transaction as
  the change.
- Access (`can_access` / `may_access`): the owner or an `admin`. To anyone
  else the note does not exist: every operation answers `note-not-found`
  (404), never "forbidden", so ids cannot be probed. Known gap: writing a
  note with an id that another person already used answers
  `note-already-exists`, which reveals that the id exists. Ids are UUIDs
  chosen by clients, so guessing one is not practical.
- Deleting is final (no soft delete). The `NoteDeleted` event keeps the
  owner and who deleted it.

### StoredFile (files)

- Id: `file_...`; each stored version of its bytes is a `blob_...`.
- Commands: `UploadFile` (client-chosen id), `ReplaceFile`, `DeleteFile`,
  and `RemoveBlob` (from the policy below).
- Rules (`features/files.feature`):
  - at most `UPLOAD_MAX_BYTES` (10 MiB by default), never empty;
  - the type is decided from the bytes (PNG, JPEG, GIF, WebP, PDF, plain
    text, otherwise `application/octet-stream`); only those five can be
    viewed in the browser, everything else is only downloaded;
  - the name keeps its last path segment, 1 to 255 characters, no control
    characters; it never becomes part of a storage key
    (`files/<file id>/<blob id>`);
  - the bytes are stored first and the row committed after; if the commit
    fails, the bytes are deleted. A replace writes a new blob.
- Events: `FileUploaded`, `FileReplaced` (with the old blob), `FileDeleted`
  (wire names `files.FileUploaded`...).
- Access: as notes; to anyone else, `file-not-found` (404).
- Links: `GET /api/files/{id}/links` signs, for the caller, a download link
  and (for viewable types) a view link, valid five minutes; using one checks
  access again, as the person it was signed for.

### Organization (organizations)

- Ids: `org_...`, and `mbr_...` for a membership.
- Commands: `RegisterOrganization`, `RenameOrganization`, `AddMember`,
  `PromoteMember`, `DemoteMember`, `RemoveMember` (also how one leaves).
- Rules (`features/organizations.feature`):
  - the name is required, at most 100 characters;
  - whoever registers it is its first manager;
  - a person is in an organization once (`already-a-member`);
  - there is always a manager (`last-manager`), also when two leave at once;
  - only people with an account can be added (`person-unknown`).
- Events: `OrganizationRegistered`, `OrganizationRenamed`, `MemberAdded`,
  `MemberRoleChanged`, `MemberRemoved` (wire names `organizations.*`).
- Access: `OrganizationRepository::member` turns an `Actor` and an
  organization into a `Member`, and everything that belongs to an
  organization is read and written with one. A stranger gets
  `organization-not-found` (404). A member who does not manage gets
  `managers-only` (403). An `admin` of the installation manages every
  organization from outside, without a membership.

### Activity (activities)

- Ids: `act_...`, and `sgn_...` for a sign-up.
- Commands: `PlanActivity`, `EditActivity`, `PublishActivity`,
  `CancelActivity`, `SignUp`, `CancelSignUp`, and `ReleaseMember` (from the
  policy below).
- States: draft → published → cancelled; a draft can be cancelled too.
  Cancelled is the end.
- Rules (`features/activities.feature`):
  - title of at most 120 characters; it ends after it starts, if it has an
    end; 1 to 10 000 places, never fewer than those taken;
  - the leader is a member of the same organization;
  - a draft is only seen by managers; to a member it is `activity-not-found`;
  - people sign up to a published activity that has not started and has a free
    place, once each (`already-signed-up`);
  - a `SignUp` is made and cancelled through its `Activity`, in the same
    transaction, so the last place is never taken twice;
  - cancelling needs a reason, of at most 500 characters.
- Events: `ActivityPlanned`, `ActivityEdited`, `ActivityPublished`,
  `ActivityCancelled`, `SignedUp`, `SignUpCancelled` (wire names
  `activities.*`).
- Access: through `Member`, as above. Only members sign up: an `admin` from
  outside gets `members-only` (403).

### Known gaps

- A manager who adds an email learns whether it has an account, and members
  see each other's emails. Invitations by email would close the first.
- Nobody creates accounts from the app yet, so the browser tests only have the
  administrator; two people are tested through the API (`port/tests/it`).
- An activity's page reads the first 200 sign-ups to find one's own. A manager
  with more than that may be offered to sign up again, and is refused.

## Policies

- `MemberRemoved` → cancel their sign-ups for what is still to come and take
  them off the activities they lead (`ReleaseMember`, idempotent).

- `FileReplaced`, `FileDeleted` → delete the bytes no row points at any more
  (`files.remove_unused_content`, idempotent).

- `NoteWritten`, `NoteEdited`, `NoteDeleted` → log one `info` line per event
  (`notes.log_note_activity`). It exists so the outbox path runs from the
  first day; replace it with a real policy or delete it.

## Read models

- Videos and links: `list_videos`, `list_links`, in the order they were added
  (or the other way round), a page at a time; `get_video`, `get_link`.
- `follow_video_qr(code)`, `follow_old_video_address(text)`,
  `follow_old_link_address(text)`: where a permanent address leads.
- Comments: `list_comments(viewer)`, oldest first, of one video or in one state
  if asked; filters narrow what the viewer may see and never widen it. With
  `include=video`, their videos in one more query. `get_comment(id, viewer)`.
- `visible_to(actor, page)` (query `list_notes`): the actor's notes, or every
  note for an admin, most recently updated first (ties: newest id first),
  a page at a time (`common::paginate`). Filtered in SQL. A note edited while
  someone is paging moves to the top: it is never repeated, but if it had not
  been reached it is only seen when the list is read again.
- `by_id(id, actor)` (query `get_note`): one note, `NotFound` unless
  `may_access`.
- Organizations: `list_organizations` (the actor's; every one for an admin),
  `list_memberships`, `get_organization`, `get_membership`. Newest first.
- Activities: `list_activities` of one organization, by start or by title, in
  either direction, all or in one state. Titles are ordered without accents or
  capitals. `list_sign_ups`: mine everywhere, or those for one activity (every
  one for a manager, one's own otherwise).
- With a list comes, if asked for (`include`), who leads, who signed up or what
  for: one more query for the whole page, never one per row.
- Files: `list_files` and `get_file` the same way over `FileReadModel`;
  `get_file_content` adds the bytes from storage.
