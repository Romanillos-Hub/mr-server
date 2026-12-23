//! Every address the old API answered goes on working. Its answers of the
//! last day are in `script/qr-baseline.json`; here its videos and links go
//! into this server through its own API, as an import does it, and every
//! recorded address is asked again.
use std::collections::HashSet;

use app::command::{CreateUser, PasswordGrant};
use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, header},
};
use common::jsonapi::MEDIA_TYPE;
use domain::{
    UserId,
    identity::{Email, Locale, PlainPassword, RoleName},
    link::LinkId,
    video::VideoId,
};
use http_body_util::BodyExt as _;
use serde_json::{Value, json};
use tower::ServiceExt as _;

use crate::{http::app_router, service::Service};

const BASELINE: &str = include_str!("../../../script/qr-baseline.json");

/// A built frontend, whatever `web/dist` has: its page is what a path that
/// nothing else answers would get, with a 200.
#[derive(rust_embed::RustEmbed)]
#[folder = "tests/web"]
struct Frontend;

struct Answer {
    status: u64,
    headers: HeaderMap,
    json: Value,
}

struct Server {
    router: Router,
    bearer: String,
}

impl Server {
    async fn new(service: &Service) -> Self {
        let router = app_router::<Frontend>(service, Router::new()).await;
        Self {
            router: router.unwrap(),
            bearer: admin(service).await,
        }
    }

    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Answer {
        let request = Request::builder().method(method).uri(path);
        let request = match body {
            Some(body) => request
                .header(header::AUTHORIZATION, &self.bearer)
                .header(header::CONTENT_TYPE, MEDIA_TYPE)
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        };
        let request = request.unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let (status, headers) = (
            response.status().as_u16().into(),
            response.headers().clone(),
        );
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        Answer {
            status,
            headers,
            json: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }

    async fn get(&self, path: &str) -> Answer {
        self.call(Method::GET, path, None).await
    }

    /// A database that is kept between two runs has it already.
    async fn add(&self, collection: &str, body: Value) {
        let added = self.call(Method::POST, collection, Some(body)).await;
        assert!([201, 409].contains(&added.status), "{}", added.json);
    }

    /// Every id in a list, whatever other tests put in it.
    async fn ids(&self, list: &str) -> HashSet<String> {
        let (mut ids, mut next) = (HashSet::new(), Some(list.to_owned()));
        while let Some(page) = next {
            let page = self.get(&page).await;
            assert_eq!(page.status, 200);
            let items = page.json["data"].as_array().unwrap();
            ids.extend(items.iter().map(|item| text(&item["id"]).to_owned()));
            next = page.json["links"]["next"].as_str().map(str::to_owned);
        }
        ids
    }

    /// Where an old address leads, and what is there.
    async fn follow(&self, path: &str) -> (String, Value) {
        let redirect = self.get(path).await;
        assert_eq!(redirect.status, 307, "{path}");
        let location = redirect.headers[header::LOCATION].to_str().unwrap();
        let found = self.get(location).await;
        assert_eq!(found.status, 200, "{location}");
        (location.to_owned(), found.json["data"].clone())
    }
}

async fn admin(service: &Service) -> String {
    const PASSWORD: &str = "correct horse battery staple";
    let command = &service.app().await.unwrap().command;
    let email = format!("{}@mr-server.test", UserId::generate());
    let user = CreateUser {
        id: UserId::generate(),
        email: Email::parse(&email).unwrap(),
        locale: Locale::parse("es").unwrap(),
        password: PlainPassword::parse(PASSWORD.into()).unwrap(),
        roles: vec![RoleName::parse("admin").unwrap()],
    };
    command.create_user.handle(user).await.unwrap();
    let grant = PasswordGrant {
        username: email,
        password: PASSWORD.into(),
    };
    let pair = command.password_grant.handle(grant).await.unwrap();
    format!("Bearer {}", pair.access_token)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

/// What the old API said about a link, in this one's words.
fn link_attributes(old: &Value) -> Value {
    let description = old["description"].as_str().filter(|d| !d.is_empty());
    json!({
        "kind": old["type"], "name": old["name"], "icon": old["icon"], "href": old["href"],
        "description": description,
    })
}

/// The same for a video. The old descriptions have a backslash and an `n`
/// where a line ends.
fn video_attributes(old: &Value) -> Value {
    // `null` when it had none.
    let links = old["link"].as_array().into_iter().flatten();
    let links: Vec<Value> = links.map(link_attributes).collect();
    json!({
        "title": old["title"],
        "description": text(&old["description"]).replace("\\n", "\n").trim(),
        "imageUrl": old["image"],
        "videoUrl": old["url"],
        "position": { "latitude": old["latlng"][0], "longitude": old["latlng"][1] },
        "downloadUrl": old["downloadLink"],
        "postUrl": old["postURL"],
        "qrCode": old["qr"],
        "videoLinks": links,
    })
}

fn video_id(old: &Value) -> String {
    VideoId::from_old_id(text(&old["id"])).unwrap().to_string()
}

fn link_id(old: &Value) -> String {
    LinkId::from_old_id(text(&old["id"])).unwrap().to_string()
}

/// Every attribute that was sent is there.
fn assert_says(found: &Value, expected: &Value) {
    for (name, value) in expected.as_object().unwrap() {
        assert_eq!(
            &found["attributes"][name], value,
            "{name} of {}",
            found["id"]
        );
    }
}

// scenario: escanear-el-qr-de-la-app / Android sigue encontrando los datos con los que reconoce la app
// scenario: usar-las-direcciones-antiguas / Las direcciones en plural siguen sin existir
#[tokio::test]
async fn every_recorded_address_answers_as_agreed() {
    let Some((service, _dir)) = Service::for_test() else {
        return;
    };
    let server = Server::new(&service).await;
    let baseline: Value = serde_json::from_str(BASELINE).unwrap();
    let answers = baseline["answers"].as_array().unwrap();
    let recorded = |path: &str| {
        let found = answers.iter().find(|answer| answer["path"] == path);
        found.unwrap()["json"].as_array().unwrap()
    };
    let (videos, links) = (recorded("/video"), recorded("/link"));
    assert_eq!((videos.len(), links.len()), (8, 4));
    for old in videos {
        let data = json!({
            "type": "videos", "id": video_id(old), "attributes": video_attributes(old),
        });
        server.add("/api/videos", json!({ "data": data })).await;
    }
    for old in links {
        let data = json!({
            "type": "links", "id": link_id(old), "attributes": link_attributes(old),
        });
        server.add("/api/links", json!({ "data": data })).await;
    }

    let mut asked = 0;
    for old in answers {
        let path = text(&old["path"]);
        asked += 1;
        if path == "/video" {
            let (location, _) = server.follow(path).await;
            assert_eq!(location, "/api/videos");
            let ids = videos.iter().map(video_id).collect();
            assert!(server.ids(&location).await.is_superset(&ids));
        } else if path == "/link" {
            let (location, _) = server.follow(path).await;
            assert_eq!(location, "/api/links");
            let ids = links.iter().map(link_id).collect();
            assert!(server.ids(&location).await.is_superset(&ids));
        } else if path.starts_with("/video/") {
            let (location, found) = server.follow(path).await;
            assert_eq!(location, format!("/api/videos/{}", video_id(&old["json"])));
            assert_says(&found, &video_attributes(&old["json"]));
        } else if path.starts_with("/link/") {
            let (location, found) = server.follow(path).await;
            assert_eq!(location, format!("/api/links/{}", link_id(&old["json"])));
            assert_says(&found, &link_attributes(&old["json"]));
        } else {
            // Panels, the Android declaration and what never existed: the
            // same answer, not one agreed to be another.
            let new = server.get(path).await;
            assert_eq!(json!(new.status), old["status"], "{path}");
            let header = |name| new.headers.get(name).map(|v| v.to_str().unwrap());
            assert_eq!(json!(header(header::LOCATION)), old["location"], "{path}");
            if old["status"] == 200 {
                assert_eq!(json!(header(header::CONTENT_TYPE)), old["contentType"]);
                assert_eq!(new.json, old["json"], "{path}");
            }
        }
    }
    assert_eq!(asked, 35);
    service.close().await;
}

/// `/links` is a 404 because it is reserved, not for want of a frontend; and
/// so is everything else that nobody but the server may answer.
#[tokio::test]
async fn the_frontend_answers_none_of_the_permanent_addresses() {
    let Some((service, _dir)) = Service::for_test() else {
        return;
    };
    let server = Server::new(&service).await;
    assert_eq!(server.get("/app/comments").await.status, 200);
    for path in [
        "/links",
        "/videos",
        "/links/1",
        "/links/",
        "/videos/",
        "/%76ideos",
        "/%6Cinks/",
        "/video/no-existe",
        "/link/no-existe",
        "/siempre-abierto",
        "/siempre-abierto/app/qr/otro",
        "/siempre-abierto/video/qr",
        "/.well-known/otra",
    ] {
        let answer = server.get(path).await;
        assert_eq!(answer.status, 404, "{path}");
        assert_eq!(answer.headers[header::CONTENT_TYPE], MEDIA_TYPE, "{path}");
    }
    service.close().await;
}
