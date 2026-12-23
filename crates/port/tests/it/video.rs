//! `api/openapi/video.yaml` through the real router.
use domain::video::VideoId;
use serde_json::{Value, json};

use crate::village::{ANYONE, Village, video, video_link};

const VIDEOS: &str = "/api/videos";

// scenario: ver-los-videos-sin-cuenta / Veo la lista de vídeos sin haber entrado
// scenario: ver-los-videos-sin-cuenta / Con sesión y sin administrar veo lo mismo
#[tokio::test]
async fn anyone_sees_every_video_in_the_order_they_were_added() {
    let v = Village::new().await;
    v.video("Lavadero", json!({})).await;
    v.video("Fuente vieja", json!({})).await;
    let anonymous = v.get(ANYONE, VIDEOS).await.ok();
    assert_eq!(v.get(Some(&v.member), VIDEOS).await.ok(), anonymous);
    let titles = async |list| v.each(ANYONE, list, "title").await;
    assert_eq!(titles(VIDEOS).await, ["Lavadero", "Fuente vieja"]);
    let newest_first = "/api/videos?sort=-createdAt";
    assert_eq!(titles(newest_first).await, ["Fuente vieja", "Lavadero"]);

    let first = v.get(ANYONE, "/api/videos?page[size]=1").await.ok();
    let next = first["links"]["next"].as_str().unwrap();
    assert_eq!(titles(next).await, ["Fuente vieja"]);
}

// scenario: ver-los-videos-sin-cuenta / Veo un vídeo con sus enlaces
#[tokio::test]
async fn a_video_is_read_whole_as_it_was_added() {
    let v = Village::new().await;
    let link = video_link("Romance de la loba parda", "https://ejemplo.org/romance");
    let mut sent = video(
        "Monumento al pastor",
        json!({ "qrCode": "codigo-pastor", "videoLinks": [link] }),
    );
    let made = v.post(Some(&v.admin), VIDEOS, sent.clone()).await;
    let path = format!("{VIDEOS}/{}", sent["data"]["id"].as_str().unwrap());
    assert_eq!(made.leads_to(), (201, path.as_str()));

    let read = v.get(ANYONE, &path).await.ok();
    assert_eq!(read, made.body);
    let attributes = &mut sent["data"]["attributes"];
    attributes["createdAt"] = json!("2027-01-15T08:00:00Z");
    attributes["updatedAt"] = json!("2027-01-15T08:00:00Z");
    assert_eq!(read["data"], sent["data"]);
}

// scenario: ver-los-videos-sin-cuenta / Sin vídeos, la lista está vacía
#[tokio::test]
async fn without_videos_the_list_is_empty() {
    let v = Village::new().await;
    assert_eq!(v.get(ANYONE, VIDEOS).await.ok()["data"], json!([]));
}

// scenario: ver-los-videos-sin-cuenta / Un vídeo que no existe se dice que no existe
#[tokio::test]
async fn a_video_that_does_not_exist_is_a_404() {
    let v = Village::new().await;
    let path = format!("{VIDEOS}/{}", VideoId::generate());
    let answer = v.get(ANYONE, &path).await;
    assert_eq!(answer.refusal(), (404, "video-not-found", ""));
}

// scenario: anadir-un-video / Añado un vídeo completo
// scenario: anadir-un-video / Añado un vídeo de un sitio sin panel
#[tokio::test]
async fn an_added_video_is_for_everyone_and_its_code_works() {
    let v = Village::new().await;
    let post = "https://blog.romanillos.net/palomar/";
    v.video(
        "Palomar",
        json!({ "qrCode": "codigo-palomar", "postUrl": post }),
    )
    .await;
    // Two places without a panel do not get in each other's way.
    for none in [
        json!({}),
        json!({ "qrCode": null }),
        json!({ "qrCode": " " }),
    ] {
        let id = v.video("Sin panel", none).await;
        let read = v.get(ANYONE, &format!("{VIDEOS}/{id}")).await.ok();
        assert_eq!(read["data"]["attributes"]["qrCode"], Value::Null);
    }
    assert_eq!(v.each(ANYONE, VIDEOS, "title").await[0], "Palomar");
    let panel = "/siempre-abierto/video/qr/codigo-palomar";
    assert_eq!(v.get(ANYONE, panel).await.leads_to(), (307, post));
}

// scenario: anadir-un-video / No se añade si falta un dato
#[tokio::test]
async fn a_video_without_something_it_needs_is_not_added() {
    let v = Village::new().await;
    let at = |name: &str| format!("/data/attributes/{name}");
    for (name, slug) in [
        ("title", "video-title-required"),
        ("description", "video-description-required"),
        ("imageUrl", "web-address-required"),
        ("videoUrl", "web-address-required"),
        ("downloadUrl", "web-address-required"),
        ("postUrl", "web-address-required"),
    ] {
        let mut sent = video("Palomar", json!({ name: " " }));
        let blank = v.post(Some(&v.admin), VIDEOS, sent.clone()).await;
        assert_eq!(blank.refusal(), (400, slug, at(name).as_str()));
        let attributes = sent["data"]["attributes"].as_object_mut().unwrap();
        attributes.remove(name);
        let missing = v.post(Some(&v.admin), VIDEOS, sent).await;
        assert_eq!(missing.refusal().1, "invalid-request", "{name}");
    }
    for name in ["latitude", "longitude"] {
        let mut sent = video("Palomar", json!({}));
        let position = sent["data"]["attributes"]["position"].as_object_mut();
        position.unwrap().remove(name);
        let missing = v.post(Some(&v.admin), VIDEOS, sent).await;
        assert_eq!(missing.refusal().1, "invalid-request", "{name}");
    }
    // Everything that is wrong is said at once.
    let sent = video("", json!({ "imageUrl": "", "qrCode": "a b" }));
    let answer = v.post(Some(&v.admin), VIDEOS, sent).await;
    assert_eq!(answer.body["errors"].as_array().unwrap().len(), 3);
    assert_eq!(v.get(ANYONE, VIDEOS).await.ok()["data"], json!([]));
}

// scenario: anadir-un-video / La posición tiene que existir en el mapa
#[tokio::test]
async fn a_position_has_to_be_on_the_map() {
    let v = Village::new().await;
    for (latitude, longitude, wrong) in [
        (90.0, 0.0, None),
        (0.0, -180.0, None),
        (90.1, 0.0, Some(("video-latitude-invalid", "latitude"))),
        (0.0, -180.1, Some(("video-longitude-invalid", "longitude"))),
    ] {
        let position = json!({ "latitude": latitude, "longitude": longitude });
        let sent = video("Palomar", json!({ "position": position }));
        let answer = v.post(Some(&v.admin), VIDEOS, sent).await;
        if let Some((slug, name)) = wrong {
            let at = format!("/data/attributes/position/{name}");
            assert_eq!(answer.refusal(), (400, slug, at.as_str()));
        } else {
            assert_eq!(answer.ok()["data"]["attributes"]["position"], position);
        }
    }
}

// scenario: anadir-un-video / Una dirección que no es web se rechaza
#[tokio::test]
async fn an_address_that_is_not_the_web_is_refused() {
    let v = Village::new().await;
    let sent = video("Palomar", json!({ "postUrl": "javascript:alert(1)" }));
    let answer = v.post(Some(&v.admin), VIDEOS, sent).await;
    let refusal = (400, "web-address-invalid", "/data/attributes/postUrl");
    assert_eq!(answer.refusal(), refusal);
}

// scenario: anadir-un-video / No puedo repetir el código de otro vídeo
// scenario: editar-un-video / No puedo ponerle el código de otro vídeo
#[tokio::test]
async fn no_two_videos_have_the_same_code() {
    let v = Village::new().await;
    let code = json!({ "qrCode": "codigo-fuente" });
    v.video("Fuente vieja", code.clone()).await;
    let lavadero = v.video("Lavadero", json!({})).await;
    let refusal = (409, "video-qr-code-taken", "/data/attributes/qrCode");

    let added = v
        .post(Some(&v.admin), VIDEOS, video("Otro", code.clone()))
        .await;
    assert_eq!(added.refusal(), refusal);
    let edited = v.patch(Some(&v.admin), "videos", &lavadero, code).await;
    assert_eq!(edited.refusal(), refusal);
    assert_eq!(v.each(ANYONE, VIDEOS, "title").await.len(), 2);
}

// scenario: anadir-un-video / Sin administrar no se puede añadir
#[tokio::test]
async fn only_an_admin_adds_a_video() {
    let v = Village::new().await;
    for (who, refusal) in v.not_admins() {
        let answer = v.post(who, VIDEOS, video("Palomar", json!({}))).await;
        assert_eq!(answer.refusal(), refusal);
    }
    assert_eq!(v.get(ANYONE, VIDEOS).await.ok()["data"], json!([]));
}

#[tokio::test]
async fn an_id_is_used_once() {
    let v = Village::new().await;
    let sent = video("Palomar", json!({}));
    v.post(Some(&v.admin), VIDEOS, sent.clone()).await.ok();
    let again = v.post(Some(&v.admin), VIDEOS, sent).await;
    assert_eq!(again.refusal(), (409, "video-already-exists", "/data/id"));
}

/// "Lavadero", with a link, a code and a published comment.
async fn lavadero(v: &Village) -> String {
    let link = video_link("Romance", "https://ejemplo.org/la-loba-parda");
    let attributes = json!({ "qrCode": "codigo-lavadero", "videoLinks": [link] });
    let id = v.video("Lavadero", attributes).await;
    v.approved_comment(&id, "Ada").await;
    v.tick();
    id
}

// scenario: editar-un-video / Cambio un dato y el resto se conserva
#[tokio::test]
async fn an_edit_changes_what_it_says_and_nothing_else() {
    let v = Village::new().await;
    let id = lavadero(&v).await;
    let path = format!("{VIDEOS}/{id}");
    let mut expected = v.get(ANYONE, &path).await.ok();
    let change = json!({ "description": "Se restauró en 2020." });
    let saved = v.patch(Some(&v.admin), "videos", &id, change).await.ok();
    let attributes = &mut expected["data"]["attributes"];
    attributes["description"] = json!("Se restauró en 2020.");
    attributes["updatedAt"] = saved["data"]["attributes"]["updatedAt"].clone();
    assert_eq!(saved, expected);
    assert_eq!(v.get(ANYONE, &path).await.ok(), expected);
    let comments = format!("/api/comments?filter[video]={id}");
    assert_eq!(v.each(ANYONE, &comments, "name").await, ["Ada"]);

    // The code is the one thing that can be taken away.
    let gone = v
        .patch(Some(&v.admin), "videos", &id, json!({ "qrCode": null }))
        .await;
    assert_eq!(gone.ok()["data"]["attributes"]["qrCode"], Value::Null);
}

// scenario: editar-un-video / No puedo dejar vacío un dato obligatorio
#[tokio::test]
async fn what_a_video_needs_cannot_be_emptied() {
    let v = Village::new().await;
    let id = lavadero(&v).await;
    let path = format!("{VIDEOS}/{id}");
    let before = v.get(ANYONE, &path).await.ok();
    let empty = v
        .patch(Some(&v.admin), "videos", &id, json!({ "title": "" }))
        .await;
    let refusal = (400, "video-title-required", "/data/attributes/title");
    assert_eq!(empty.refusal(), refusal);
    let null = v
        .patch(Some(&v.admin), "videos", &id, json!({ "title": null }))
        .await;
    assert_eq!(
        null.refusal(),
        (400, "invalid-request", "/data/attributes/title")
    );
    assert_eq!(v.get(ANYONE, &path).await.ok(), before);
}

// scenario: editar-un-video / No puedo editar un vídeo que ya se borró
// scenario: borrar-un-video / Borrar dos veces avisa de que ya no existe
#[tokio::test]
async fn a_deleted_video_stays_deleted() {
    let v = Village::new().await;
    let id = lavadero(&v).await;
    let path = format!("{VIDEOS}/{id}");
    assert_eq!(v.delete(Some(&v.admin), &path).await.status, 204);
    let change = json!({ "title": "Otra vez" });
    let edited = v.patch(Some(&v.admin), "videos", &id, change).await;
    assert_eq!(edited.refusal(), (404, "video-not-found", ""));
    let again = v.delete(Some(&v.admin), &path).await;
    assert_eq!(again.refusal(), (404, "video-not-found", ""));
    assert_eq!(v.get(ANYONE, &path).await.status, 404);
}

// scenario: editar-un-video / Sin administrar no se puede editar
// scenario: gestionar-los-enlaces-de-un-video / Sin administrar no se cambian los enlaces
// scenario: borrar-un-video / Sin administrar no se puede borrar
#[tokio::test]
async fn only_an_admin_changes_a_video_or_its_links() {
    let v = Village::new().await;
    let id = lavadero(&v).await;
    let path = format!("{VIDEOS}/{id}");
    let before = v.get(ANYONE, &path).await.ok();
    let (href, other) = (
        "https://ejemplo.org/la-loba-parda",
        "https://ejemplo.org/otra",
    );
    let missing = VideoId::generate().to_string();
    for (who, refusal) in v.not_admins() {
        for change in [
            json!({ "title": "Mío" }),
            // Add a link, edit it, delete it.
            json!({ "videoLinks": [video_link("Romance", href), video_link("Otra", other)] }),
            json!({ "videoLinks": [video_link("Otro nombre", href)] }),
            json!({ "videoLinks": [] }),
        ] {
            let answer = v.patch(who, "videos", &id, change.clone()).await;
            assert_eq!(answer.refusal(), refusal, "{change}");
            // The same whether or not the video exists.
            let answer = v.patch(who, "videos", &missing, change).await;
            assert_eq!(answer.refusal(), refusal);
        }
        assert_eq!(v.delete(who, &path).await.refusal(), refusal);
    }
    assert_eq!(v.get(ANYONE, &path).await.ok(), before);
}

// scenario: borrar-un-video / Borro un vídeo tras confirmarlo
#[tokio::test]
async fn deleting_a_video_takes_its_comments_with_it() {
    let v = Village::new().await;
    let id = lavadero(&v).await;
    let pending = v.comment(&id, "Noa").await;
    let other = v.video("Fuente vieja", json!({})).await;
    v.approved_comment(&other, "Eva").await;

    let path = format!("{VIDEOS}/{id}");
    assert_eq!(v.delete(Some(&v.admin), &path).await.status, 204);
    assert_eq!(v.each(ANYONE, VIDEOS, "title").await, ["Fuente vieja"]);
    for who in [ANYONE, Some(&v.admin)] {
        assert_eq!(v.each(who, "/api/comments", "name").await, ["Eva"]);
        let gone = v.get(who, &format!("/api/comments/{pending}")).await;
        assert_eq!(gone.refusal(), (404, "comment-not-found", ""));
    }
    let panel = v
        .get(ANYONE, "/siempre-abierto/video/qr/codigo-lavadero")
        .await;
    assert_eq!(panel.leads_to(), (307, "https://blog.romanillos.net"));
}

/// The links of a video, as names.
async fn links_of(v: &Village, id: &str) -> Vec<String> {
    let read = v.get(ANYONE, &format!("{VIDEOS}/{id}")).await.ok();
    let links = read["data"]["attributes"]["videoLinks"].as_array();
    let names = links.unwrap().iter().map(|l| l["name"].as_str().unwrap());
    names.map(str::to_owned).collect()
}

// scenario: gestionar-los-enlaces-de-un-video / Añado un enlace con descripción
// scenario: gestionar-los-enlaces-de-un-video / Edito un enlace cuya dirección lleva guiones
// scenario: gestionar-los-enlaces-de-un-video / Borro un enlace
#[tokio::test]
async fn the_links_of_a_video_are_written_whole() {
    let v = Village::new().await;
    let id = v.video("Monumento al pastor", json!({})).await;
    let romance = video_link("Romance", "https://ejemplo.org/la-loba-parda");
    let canciones = video_link("Canciones", "https://ejemplo.org/canciones");
    let write = async |links: Value| {
        let change = json!({ "videoLinks": links });
        let saved = v.patch(Some(&v.admin), "videos", &id, change).await.ok();
        saved["data"]["attributes"]["videoLinks"].clone()
    };
    assert_eq!(write(json!([romance])).await, json!([romance]));
    write(json!([romance, canciones])).await;
    assert_eq!(links_of(&v, &id).await, ["Romance", "Canciones"]);

    let mut renamed = romance.clone();
    renamed["name"] = json!("La loba parda");
    let saved = write(json!([renamed, canciones])).await;
    assert_eq!(saved, json!([renamed, canciones]));
    write(json!([canciones])).await;
    assert_eq!(links_of(&v, &id).await, ["Canciones"]);
}

// scenario: gestionar-los-enlaces-de-un-video / No se guarda si falta un dato
// scenario: gestionar-los-enlaces-de-un-video / Una dirección que no es web se rechaza
// scenario: gestionar-los-enlaces-de-un-video / No se repite la misma dirección en un vídeo
#[tokio::test]
async fn a_wrong_link_is_pointed_at_and_nothing_is_saved() {
    let v = Village::new().await;
    let good = video_link("Romance", "https://ejemplo.org/romance");
    let id = v
        .video("Monumento al pastor", json!({ "videoLinks": [good] }))
        .await;
    let javascript = "javascript:alert(1)";
    for (name, value, slug) in [
        ("kind", "", "link-kind-required"),
        ("name", " ", "link-name-required"),
        ("icon", "", "link-icon-required"),
        ("href", "", "web-address-required"),
        ("href", javascript, "web-address-invalid"),
        ("href", "https://ejemplo.org/romance", "video-link-repeated"),
    ] {
        let mut wrong = video_link("Otra", "https://ejemplo.org/otra");
        wrong[name] = json!(value);
        let change = json!({ "videoLinks": [good, wrong] });
        let answer = v.patch(Some(&v.admin), "videos", &id, change).await;
        let at = format!("/data/attributes/videoLinks/1/{name}");
        assert_eq!(answer.refusal(), (400, slug, at.as_str()));
    }
    assert_eq!(links_of(&v, &id).await, ["Romance"]);
}
