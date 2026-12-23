//! One contract suite for the link repository and read model, run against
//! every implementation: see `video.rs`. The libSQL database is shared by
//! every test, so assertions look only at the test's own ids.
use std::sync::Arc;

use adapter::link::{LinkLibsqlRepository, LinkMemoryRepository};
use app::{
    io::LinkView,
    query::{CreationSort, LinkReadModel},
};
use common::{
    clock::truncate_to_micros,
    paginate::{Sort, SortedRequest},
};
use domain::{
    Actor, Role, UserId, WebAddress,
    link::{
        Link, LinkChanges, LinkContent, LinkDescription, LinkError, LinkIcon, LinkId, LinkKind,
        LinkName, LinkRepository, LinkUpdateFn,
    },
};
use time::{Duration, OffsetDateTime};

struct Backend {
    repo: Arc<dyn LinkRepository>,
    read: Arc<dyn LinkReadModel>,
}

async fn memory() -> Option<Backend> {
    let links = Arc::new(LinkMemoryRepository::default());
    Some(Backend {
        repo: links.clone(),
        read: links,
    })
}

async fn libsql() -> Option<Backend> {
    let links = Arc::new(LinkLibsqlRepository::new(database().await?));
    Some(Backend {
        repo: links.clone(),
        read: links,
    })
}

/// libSQL cases run only when `LIBSQL_TEST_URL` is set; `just test` does.
async fn database() -> Option<Arc<::libsql::Database>> {
    let Ok(url) = std::env::var("LIBSQL_TEST_URL") else {
        eprintln!("LIBSQL_TEST_URL not set: skipping libSQL contract test");
        return None;
    };
    let token = std::env::var("LIBSQL_TEST_AUTH_TOKEN").ok();
    let db = common::db::connect_libsql(&url, token.as_deref(), true).await;
    Some(db.unwrap())
}

fn person(role: Role) -> Actor {
    Actor {
        id: UserId::generate(),
        role,
    }
}

fn t0() -> OffsetDateTime {
    truncate_to_micros(OffsetDateTime::now_utc())
}

fn new_link(id: LinkId, at: OffsetDateTime) -> Link {
    let content = LinkContent {
        kind: LinkKind::new("document").unwrap(),
        name: LinkName::new("Breve Historia").unwrap(),
        icon: LinkIcon::new("https://ejemplo.org/icono.webp").unwrap(),
        href: WebAddress::new("https://ejemplo.org/historia").unwrap(),
        description: LinkDescription::optional("De dónde venimos").unwrap(),
    };
    Link::add(id, &person(Role::Admin), content, at).unwrap()
}

async fn added(b: &Backend, at: OffsetDateTime) -> Link {
    let link = new_link(LinkId::generate(), at);
    b.repo.add(&link).await.unwrap();
    link
}

fn edit(changes: LinkChanges, at: OffsetDateTime) -> LinkUpdateFn<'static> {
    Box::new(move |link| {
        link.edit(changes, at);
        Ok(())
    })
}

async fn every_field_is_read_as_it_was_written(b: Backend) {
    let at = t0();
    let link = added(&b, at).await;
    let read = b.read.by_id(link.id()).await.unwrap();
    assert_eq!(read, LinkView::from(&link));
    let twin = b.repo.add(&new_link(link.id(), at)).await;
    assert!(matches!(twin, Err(LinkError::AlreadyExists)));

    let changes = LinkChanges {
        kind: Some(LinkKind::new("link").unwrap()),
        name: Some(LinkName::new("Otra").unwrap()),
        icon: Some(LinkIcon::new("blog").unwrap()),
        href: Some(WebAddress::new("https://otro.org").unwrap()),
        description: Some(None),
    };
    let admin = person(Role::Admin);
    let later = at + Duration::SECOND;
    let update = b.repo.update(link.id(), &admin, edit(changes, later));
    let saved = LinkView::from(&update.await.unwrap());
    assert_eq!(b.read.by_id(link.id()).await.unwrap(), saved);
    assert_eq!((saved.created_at, saved.updated_at), (at, later));
    assert_eq!(
        (saved.content.kind.as_str(), saved.content.description),
        ("link", None)
    );
}

async fn only_an_admin_changes_one_and_a_missing_one_is_not_found(b: Backend) {
    let link = added(&b, t0()).await;
    let missing = LinkId::generate();
    let (member, admin) = (person(Role::Member), person(Role::Admin));
    let nothing = || edit(LinkChanges::default(), t0());
    for id in [link.id(), missing] {
        let update = b.repo.update(id, &member, nothing()).await;
        assert!(matches!(update, Err(LinkError::AdminsOnly)));
        let delete = b.repo.delete(id, &member).await;
        assert!(matches!(delete, Err(LinkError::AdminsOnly)));
    }
    b.repo.delete(link.id(), &admin).await.unwrap();
    for id in [link.id(), missing] {
        let update = b.repo.update(id, &admin, nothing()).await;
        assert!(matches!(update, Err(LinkError::NotFound)));
        let delete = b.repo.delete(id, &admin).await;
        assert!(matches!(delete, Err(LinkError::NotFound)));
        assert!(matches!(b.read.by_id(id).await, Err(LinkError::NotFound)));
    }
}

async fn the_pages_follow_one_another_both_ways(b: Backend) {
    let at = t0();
    let mut expected = Vec::new();
    for n in 0..4 {
        let when = at + Duration::microseconds(n / 2);
        expected.push((when, added(&b, when).await.id()));
    }
    expected.sort_unstable();
    let mut expected: Vec<LinkId> = expected.into_iter().map(|(_, id)| id).collect();
    for sort in ["createdAt", "-createdAt"] {
        let sort: Sort<CreationSort> = sort.parse().unwrap();
        let (mut ids, mut after) = (Vec::new(), None);
        loop {
            let request = SortedRequest::new(Some(3), sort, after).unwrap();
            let page = b.read.list(&request).await.unwrap();
            ids.extend(page.items.iter().map(|link| link.id));
            after = page.next;
            if after.is_none() {
                break;
            }
        }
        ids.retain(|id| expected.contains(id));
        assert_eq!(ids, expected, "{sort}");
        expected.reverse();
    }
}

macro_rules! contract_suite {
    ($($case:ident),+ $(,)?) => {
        contract_suite!(@ memory: $($case),+);
        contract_suite!(@ libsql: $($case),+);
    };
    (@ $backend:ident: $($case:ident),+) => {
        mod $backend {
            $(
                #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
                async fn $case() {
                    if let Some(backend) = super::$backend().await {
                        super::$case(backend).await;
                    }
                }
            )+
        }
    };
}

contract_suite!(
    every_field_is_read_as_it_was_written,
    only_an_admin_changes_one_and_a_missing_one_is_not_found,
    the_pages_follow_one_another_both_ways,
);
