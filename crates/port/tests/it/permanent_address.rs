//! The addresses outside `/api` that must never change. The recorded answers
//! of the API they come from are checked in the service crate.
use std::sync::Arc;

use app::{
    command::{AddLink, AddVideo},
    io::VideoView,
    query::{CreationSort, VideoReadModel},
};
use axum::http::{Method, header::CACHE_CONTROL};
use common::paginate::{Page, SortedCursor, SortedRequest};
use domain::{
    Actor, Role, UserId, WebAddress,
    link::{LinkContent, LinkIcon, LinkId, LinkKind, LinkName},
    video::{
        Latitude, Longitude, Position, QrCode, VideoContent, VideoDescription, VideoError, VideoId,
        VideoLinks, VideoTitle,
    },
};
use serde_json::json;

use crate::village::{ANYONE, Village};

const BLOG: &str = "https://blog.romanillos.net";
const PANEL: &str = "/siempre-abierto/video/qr/codigo-lavadero";
const APP: &str = "/siempre-abierto/app/qr/47244846-5012-4e30-9fd7-e700b5c20df5";
const OLD_VIDEO: &str = "69cf954f55998a1d94caca2c";
const OLD_LINK: &str = "69cf9a4312ea38748486dc2a";

async fn lavadero(v: &Village) -> String {
    let post = format!("{BLOG}/lavadero/");
    v.video(
        "Lavadero",
        json!({ "qrCode": "codigo-lavadero", "postUrl": post }),
    )
    .await
}

// scenario: escanear-el-qr-de-un-video / Un código conocido lleva a la entrada del blog de su vídeo
// scenario: escanear-el-qr-de-un-video / Un código desconocido lleva a la portada del blog
#[tokio::test]
async fn a_panel_leads_to_its_post_and_an_unknown_one_to_the_blog() {
    let v = Village::new().await;
    lavadero(&v).await;
    let post = "https://blog.romanillos.net/lavadero/";
    let shared = format!("{PANEL}?utm_source=panel");
    for path in [PANEL, shared.as_str()] {
        let answer = v.get(ANYONE, path).await;
        assert_eq!(answer.leads_to(), (307, post));
        assert_eq!(answer.headers[CACHE_CONTROL], "no-store");
    }
    for unknown in ["no-existe", "CODIGO-LAVADERO", "pe%C3%B1a", "%FF", "a%2Fb"] {
        let path = format!("/siempre-abierto/video/qr/{unknown}");
        let answer = v.get(ANYONE, &path).await;
        assert_eq!(answer.leads_to(), (307, BLOG), "{unknown}");
        assert_eq!(answer.headers[CACHE_CONTROL], "no-store");
    }
}

#[tokio::test]
async fn a_slash_behind_a_panels_address_changes_nothing() {
    let v = Village::new().await;
    lavadero(&v).await;
    for path in [PANEL, APP, "/siempre-abierto/video/qr/no-existe"] {
        let (without, with) = (
            v.get(ANYONE, path).await,
            v.get(ANYONE, &format!("{path}/?utm_source=panel")).await,
        );
        assert_eq!(with.status, 307, "{path}/");
        assert_eq!(with.leads_to(), without.leads_to(), "{path}/");
        assert_eq!(with.headers[CACHE_CONTROL], "no-store");
    }
    let v = v.get(ANYONE, "/siempre-abierto/app/qr/otro/").await;
    assert_eq!(v.status, 404);
}

/// Where the database is not there.
struct NoDatabase;

#[async_trait::async_trait]
impl VideoReadModel for NoDatabase {
    async fn by_qr_code(&self, _: &QrCode) -> Result<Option<VideoView>, VideoError> {
        Err(VideoError::infra("connection refused"))
    }
    async fn list(
        &self,
        _: &SortedRequest<CreationSort>,
    ) -> Result<Page<VideoView, SortedCursor>, VideoError> {
        Err(VideoError::infra("connection refused"))
    }
    async fn by_id(&self, _: VideoId) -> Result<VideoView, VideoError> {
        Err(VideoError::infra("connection refused"))
    }
    async fn by_ids(&self, _: &[VideoId]) -> Result<Vec<VideoView>, VideoError> {
        Err(VideoError::infra("connection refused"))
    }
}

#[tokio::test]
async fn a_panel_leads_to_the_blog_when_the_database_fails_and_nobody_keeps_it() {
    let v = Village::reading_videos_from(Arc::new(NoDatabase)).await;
    let answer = v.get(ANYONE, PANEL).await;
    assert_eq!(answer.leads_to(), (307, BLOG));
    assert_eq!(answer.headers[CACHE_CONTROL], "no-store");
    assert_eq!(v.get(ANYONE, "/api/videos").await.status, 500);
}

// scenario: escanear-el-qr-de-un-video / Si cambia la entrada del blog, el mismo panel lleva a la nueva
// scenario: escanear-el-qr-de-un-video / El QR de un vídeo borrado lleva a la portada del blog
#[tokio::test]
async fn a_panel_follows_what_happens_to_its_video() {
    let v = Village::new().await;
    let id = lavadero(&v).await;
    let new = "https://blog.romanillos.net/lavadero-nuevo/";
    v.patch(Some(&v.admin), "videos", &id, json!({ "postUrl": new }))
        .await
        .ok();
    assert_eq!(v.get(ANYONE, PANEL).await.leads_to(), (307, new));
    v.delete(Some(&v.admin), &format!("/api/videos/{id}")).await;
    assert_eq!(v.get(ANYONE, PANEL).await.leads_to(), (307, BLOG));
}

// scenario: escanear-el-qr-de-la-app / El QR de la app lleva a su ficha en Google Play
// scenario: escanear-el-qr-de-la-app / Otro código de app no existe
#[tokio::test]
async fn the_app_has_one_panel() {
    let v = Village::new().await;
    let play = "https://play.google.com/store/apps/details?id=com.romanillos.pack&gl=ES";
    assert_eq!(v.get(ANYONE, APP).await.leads_to(), (307, play));
    let other = "/siempre-abierto/app/qr/47244846-5012-4e30-9fd7-000000000000";
    assert_eq!(v.get(ANYONE, other).await.status, 404);
}

/// Put in with the ids an import gives them.
async fn from_the_old_api(v: &Village) -> (VideoId, LinkId) {
    let actor = Actor {
        id: UserId::generate(),
        role: Role::Admin,
    };
    let address = |text: &str| WebAddress::new(text).unwrap();
    let video_id = VideoId::from_old_id(OLD_VIDEO).unwrap();
    let content = VideoContent {
        title: VideoTitle::new("Lavadero").unwrap(),
        description: VideoDescription::new("Aquí se lavaba.").unwrap(),
        image_url: address(BLOG),
        video_url: address(BLOG),
        position: Position {
            latitude: Latitude::new(41.0).unwrap(),
            longitude: Longitude::new(-2.0).unwrap(),
        },
        download_url: address(BLOG),
        post_url: address(BLOG),
        qr_code: Some(QrCode::new("codigo-lavadero").unwrap()),
        links: VideoLinks::default(),
    };
    let command = &v.application().command;
    let add = AddVideo {
        video_id,
        actor,
        content,
    };
    command.add_video.handle(add).await.unwrap();
    let link_id = LinkId::from_old_id(OLD_LINK).unwrap();
    let content = LinkContent {
        kind: LinkKind::new("link").unwrap(),
        name: LinkName::new("Blog Mi Romanillos").unwrap(),
        icon: LinkIcon::new("blog").unwrap(),
        href: address(BLOG),
        description: None,
    };
    let add = AddLink {
        link_id,
        actor,
        content,
    };
    command.add_link.handle(add).await.unwrap();
    (video_id, link_id)
}

// scenario: usar-las-direcciones-antiguas / Cada dirección antigua lleva a lo mismo de antes
// scenario: usar-las-direcciones-antiguas / Un elemento que no existe se dice que no existe
#[tokio::test]
async fn an_old_address_leads_to_the_same_thing_as_before() {
    let v = Village::new().await;
    let (video, link) = from_the_old_api(&v).await;
    let (video, link) = (format!("/api/videos/{video}"), format!("/api/links/{link}"));
    for (old, new) in [
        ("/video".to_owned(), "/api/videos"),
        ("/link".to_owned(), "/api/links"),
        (format!("/video/{OLD_VIDEO}"), video.as_str()),
        ("/video/codigo-lavadero".to_owned(), &video),
        (format!("/link/{OLD_LINK}"), &link),
    ] {
        assert_eq!(v.get(ANYONE, &old).await.leads_to(), (307, new));
        v.get(ANYONE, new).await.ok();
    }
    // Neither a video's id nor a code finds a link, nor the other way round.
    for path in [
        "/video/no-existe".to_owned(),
        "/link/no-existe".to_owned(),
        "/link/codigo-lavadero".to_owned(),
        "/video/%FF".to_owned(),
        format!("/video/{OLD_LINK}"),
        format!("/link/{OLD_VIDEO}"),
    ] {
        assert_eq!(v.get(ANYONE, &path).await.status, 404, "{path}");
    }
}

/// A code can look like an old id; the id goes first, as it did.
#[tokio::test]
async fn a_code_that_looks_like_an_old_id_works_too() {
    let v = Village::new().await;
    let code = "aaaaaaaaaaaaaaaaaaaaaaaa";
    let id = v.video("Lavadero", json!({ "qrCode": code })).await;
    let answer = v.get(ANYONE, &format!("/video/{code}")).await;
    assert_eq!(
        answer.leads_to(),
        (307, format!("/api/videos/{id}").as_str())
    );
}

// scenario: usar-las-direcciones-antiguas / Por las direcciones antiguas no se puede cambiar nada
#[tokio::test]
async fn nothing_is_changed_through_a_permanent_address() {
    let v = Village::new().await;
    from_the_old_api(&v).await;
    for path in [
        &format!("/video/{OLD_VIDEO}"),
        "/video",
        "/link",
        PANEL,
        APP,
        "/.well-known/assetlinks.json",
    ] {
        for method in [Method::DELETE, Method::POST, Method::PUT, Method::PATCH] {
            let answer = v.call(Some(&v.admin), method, path, None).await;
            assert_eq!(answer.refusal(), (405, "method-not-allowed", ""));
        }
    }
    assert_eq!(v.each(ANYONE, "/api/videos", "title").await, ["Lavadero"]);
}
