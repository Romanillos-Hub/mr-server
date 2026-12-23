//! What every resource of the JSON API does with a request, shown on videos:
//! pages, what is refused and where it points, what an edit may say, tokens
//! and the correlation id.
use axum::{
    body::Body,
    http::{Method, Request, header},
};
use common::jsonapi::MEDIA_TYPE;
use domain::{video::VideoEvent, video::VideoId};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::village::{ANYONE, Village, request, video};

const VIDEOS: &str = "/api/videos";

fn events_for(v: &Village, id: &str) -> Vec<String> {
    let events = v.outbox().into_iter();
    let own = events.filter(|e| e.payload["video_id"] == id);
    own.map(|e| e.name).collect()
}

#[tokio::test]
async fn the_link_of_a_page_leads_to_the_next_until_there_is_none() {
    let v = Village::new().await;
    for n in 0..51 {
        v.video(&format!("Sitio {n}"), json!({})).await;
    }
    let get = async |path: &str| v.get(ANYONE, path).await.ok();
    let count = |page: &Value| page["data"].as_array().unwrap().len();

    let first = get(VIDEOS).await;
    assert_eq!(count(&first), 50, "the default");
    // The link is followed as it comes.
    let last = get(first["links"]["next"].as_str().unwrap()).await;
    assert_eq!(last["data"][0]["attributes"]["title"], "Sitio 50");
    assert_eq!(count(&last), 1);
    assert_eq!(last["links"], json!({ "next": null }), "present, and null");

    let two = get("/api/videos?page[size]=2").await;
    assert_eq!(count(&two), 2);
    let next = two["links"]["next"].as_str().unwrap();
    assert!(next.starts_with("/api/videos?page%5Bsize%5D=2&page%5Bafter%5D="));
    assert_eq!(count(&get(next).await), 2);
    assert_eq!(count(&get("/api/videos?page%5Bsize%5D=100000").await), 51);
}

#[tokio::test]
async fn a_malformed_request_is_400_and_says_where() {
    let v = Village::new().await;
    let written = v.video("Lavadero", json!({})).await;
    let admin = Some(&v.admin);
    let attributes = video("Palomar", json!({}))["data"]["attributes"].clone();
    let data = |id: Value, attributes: &Value| json!({ "data": { "type": "videos", "id": id, "attributes": attributes } });
    let posts = [
        (
            json!({ "data": { "type": "videos", "attributes": attributes } }),
            "/data",
        ),
        (data(json!("nope"), &attributes), "/data/id"),
        // An id has one form: not another entity's, nor a bare UUID.
        (
            data(json!(domain::link::LinkId::generate()), &attributes),
            "/data/id",
        ),
        (
            data(json!(VideoId::generate()), &json!({ "title": "x" })),
            "/data/attributes",
        ),
        (json!({ "title": "x" }), ""),
    ];
    for (body, pointer) in posts {
        let answer = v.post(admin, VIDEOS, body.clone()).await;
        assert_eq!(
            answer.refusal(),
            (400, "invalid-request", pointer),
            "{body}"
        );
    }
    for (path, parameter) in [
        ("/api/videos/not-an-id".to_owned(), ""),
        (
            format!("/api/videos/{}", domain::link::LinkId::generate()),
            "",
        ),
        (format!("/api/videos/{}", Uuid::now_v7()), ""),
        ("/api/videos?page[after]=nope".to_owned(), "page[after]"),
        ("/api/videos?page[after]=".to_owned(), "page[after]"),
        // {"Time": "9999-12-31T23:59:59-23:59"}, which has no UTC form.
        (
            "/api/videos?page[after]=eyJzb3J0IjoiY3JlYXRlZEF0Iiwia2V5Ijp7IlRpbWUiOiI5OTk5LTEyLTMxVDIzOjU5OjU5LTIzOjU5In0sImlkIjoiMDE5YjAwMDAtMDAwMC03MDAwLTgwMDAtMDAwMDAwMDAwMDAwIn0".to_owned(),
            "page[after]",
        ),
        (
            format!("/api/videos?page[after]={}", Uuid::now_v7()),
            "page[after]",
        ),
        ("/api/videos?page[size]=many".to_owned(), "page[size]"),
        // Not built is said, not ignored.
        ("/api/videos?include=comments".to_owned(), "include"),
        (
            format!("/api/videos/{written}?fields[videos]=title"),
            "fields[videos]",
        ),
    ] {
        let answer = v.get(admin, &path).await;
        assert_eq!(
            answer.refusal(),
            (400, "invalid-request", parameter),
            "{path}"
        );
    }
}

#[tokio::test]
async fn an_edit_is_about_the_resource_of_its_address_and_what_a_person_may_change() {
    let v = Village::new().await;
    let id = v.video("Lavadero", json!({})).await;
    let path = format!("{VIDEOS}/{id}");
    let other = VideoId::generate().to_string();
    let data = |kind: &str, id: &str, attributes: Value| json!({ "data": { "type": kind, "id": id, "attributes": attributes } });
    for (body, refusal) in [
        (
            data("links", &id, json!({})),
            (409, "resource-mismatch", "/data/type"),
        ),
        (
            data("videos", &other, json!({})),
            (409, "resource-mismatch", "/data/id"),
        ),
        (
            data(
                "videos",
                &id,
                json!({ "createdAt": "2020-01-01T00:00:00Z" }),
            ),
            (403, "read-only-member", "/data/attributes/createdAt"),
        ),
        (
            data("videos", &id, json!({ "title": null })),
            (400, "invalid-request", "/data/attributes/title"),
        ),
    ] {
        let answer = v
            .call(Some(&v.admin), Method::PATCH, &path, Some(body))
            .await;
        assert_eq!(answer.refusal(), refusal);
    }
    assert_eq!(events_for(&v, &id), [VideoEvent::ADDED]);
}

#[tokio::test]
async fn an_edit_that_changes_nothing_is_not_an_edit() {
    let v = Village::new().await;
    let id = v.video("Lavadero", json!({})).await;
    let path = format!("{VIDEOS}/{id}");
    let before = v.get(ANYONE, &path).await.ok();
    for change in [json!({}), json!({ "title": "Lavadero" })] {
        v.tick();
        let saved = v.patch(Some(&v.admin), "videos", &id, change).await.ok();
        assert_eq!(saved, before);
    }
    assert_eq!(events_for(&v, &id), [VideoEvent::ADDED]);
}

#[tokio::test]
async fn without_a_valid_token_nothing_is_written() {
    let v = Village::new().await;
    let id = v.video("Lavadero", json!({})).await;
    let path = format!("{VIDEOS}/{id}");
    for (method, path) in [
        (Method::POST, VIDEOS.to_owned()),
        (Method::PATCH, path.clone()),
        (Method::DELETE, path),
    ] {
        let request = Request::builder()
            .method(method.clone())
            .uri(&path)
            .header(header::AUTHORIZATION, "Bearer not-a-token")
            .header(header::CONTENT_TYPE, MEDIA_TYPE)
            .body(Body::empty())
            .unwrap();
        let status = v.send(request).await.status();
        assert_eq!(status, 401, "{method} {path}");
    }
}

/// A role name this context does not know grants nothing.
#[tokio::test]
async fn an_unknown_role_is_a_plain_member() {
    let v = Village::new().await;
    let stranger = v.person("superuser").await;
    let answer = v
        .post(Some(&stranger), VIDEOS, video("Palomar", json!({})))
        .await;
    assert_eq!(answer.refusal(), (403, "admins-only", ""));
}

#[tokio::test]
async fn the_request_id_becomes_the_events_correlation_id() {
    let v = Village::new().await;
    let request = request(Some(&v.admin), VIDEOS)
        .method(Method::POST)
        .header(header::CONTENT_TYPE, MEDIA_TYPE)
        .header("x-request-id", "req-42")
        .body(Body::from(video("Palomar", json!({})).to_string()))
        .unwrap();
    let response = v.send(request).await;
    assert_eq!(response.headers()["x-request-id"], "req-42");
    let envelope = v.outbox().pop().unwrap();
    assert_eq!(envelope.correlation_id.as_deref(), Some("req-42"));
}
