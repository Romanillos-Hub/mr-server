//! `api/openapi/link.yaml` through the real router.
use domain::link::LinkId;
use serde_json::{Value, json};

use crate::village::{ANYONE, Village, link, video_link};

const LINKS: &str = "/api/links";

// scenario: ver-los-enlaces-sin-cuenta / Veo los enlaces generales sin haber entrado
// scenario: gestionar-los-enlaces-generales / Añado un enlace y se ve
#[tokio::test]
async fn anyone_sees_every_link_whole() {
    let v = Village::new().await;
    v.link("Blog Mi Romanillos").await;
    v.tick();
    let sent = link("Peña cultural");
    let made = v.post(Some(&v.admin), LINKS, sent.clone()).await;
    let path = format!("{LINKS}/{}", sent["data"]["id"].as_str().unwrap());
    assert_eq!(made.leads_to(), (201, path.as_str()));

    let names = v.each(ANYONE, LINKS, "name").await;
    assert_eq!(names, ["Blog Mi Romanillos", "Peña cultural"]);
    let list = v.get(ANYONE, LINKS).await.ok();
    assert_eq!(list["data"][1], made.body["data"]);
    assert_eq!(v.get(ANYONE, &path).await.ok(), made.body);
    let sent = sent["data"]["attributes"].as_object().unwrap();
    for (name, value) in sent {
        assert_eq!(&made.body["data"]["attributes"][name], value);
    }
}

// scenario: ver-los-enlaces-sin-cuenta / Los enlaces de un vídeo no salen entre los generales
// scenario: ver-los-enlaces-sin-cuenta / Sin enlaces, la lista está vacía
#[tokio::test]
async fn the_links_of_a_video_are_not_general() {
    let v = Village::new().await;
    let own = video_link("Romance de la loba parda", "https://ejemplo.org/romance");
    v.video("Monumento al pastor", json!({ "videoLinks": [own] }))
        .await;
    assert_eq!(v.get(ANYONE, LINKS).await.ok()["data"], json!([]));
}

// scenario: ver-los-enlaces-sin-cuenta / Un enlace que no existe se dice que no existe
#[tokio::test]
async fn a_link_that_does_not_exist_is_a_404() {
    let v = Village::new().await;
    let path = format!("{LINKS}/{}", LinkId::generate());
    let answer = v.get(ANYONE, &path).await;
    assert_eq!(answer.refusal(), (404, "link-not-found", ""));
}

// scenario: gestionar-los-enlaces-generales / Edito un enlace
#[tokio::test]
async fn an_edit_changes_what_it_says_and_nothing_else() {
    let v = Village::new().await;
    let id = v.link("Breve Historia").await;
    let path = format!("{LINKS}/{id}");
    let mut expected = v.get(ANYONE, &path).await.ok();
    v.tick();
    for (sent, kept) in [
        (json!("De dónde venimos"), json!("De dónde venimos")),
        (Value::Null, Value::Null),
    ] {
        let change = json!({ "description": sent });
        let saved = v.patch(Some(&v.admin), "links", &id, change).await.ok();
        let attributes = &mut expected["data"]["attributes"];
        attributes["description"] = kept;
        attributes["updatedAt"] = saved["data"]["attributes"]["updatedAt"].clone();
        assert_eq!(saved, expected);
        assert_eq!(v.get(ANYONE, &path).await.ok(), expected);
    }
}

// scenario: gestionar-los-enlaces-generales / Borro un enlace tras confirmarlo
// scenario: gestionar-los-enlaces-generales / No puedo cambiar un enlace que ya se borró
#[tokio::test]
async fn a_deleted_link_is_gone() {
    let v = Village::new().await;
    let id = v.link("Breve Historia").await;
    let path = format!("{LINKS}/{id}");
    assert_eq!(v.delete(Some(&v.admin), &path).await.status, 204);
    assert_eq!(v.get(ANYONE, LINKS).await.ok()["data"], json!([]));
    let gone = (404, "link-not-found", "");
    let edited = v
        .patch(Some(&v.admin), "links", &id, json!({ "name": "Otra" }))
        .await;
    assert_eq!(edited.refusal(), gone);
    assert_eq!(v.delete(Some(&v.admin), &path).await.refusal(), gone);
}

// scenario: gestionar-los-enlaces-generales / No se guarda con datos que no valen
#[tokio::test]
async fn a_wrong_value_is_pointed_at_and_nothing_is_saved() {
    let v = Village::new().await;
    let id = v.link("Breve Historia").await;
    let path = format!("{LINKS}/{id}");
    let before = v.get(ANYONE, &path).await.ok();
    for (name, value, slug) in [
        ("kind", "", "link-kind-required"),
        ("name", " ", "link-name-required"),
        ("icon", "", "link-icon-required"),
        ("href", "", "web-address-required"),
        ("href", "ftp://ejemplo.org", "web-address-invalid"),
    ] {
        let at = format!("/data/attributes/{name}");
        let refusal = (400, slug, at.as_str());
        let mut sent = link("Peña cultural");
        sent["data"]["attributes"][name] = json!(value);
        let added = v.post(Some(&v.admin), LINKS, sent).await;
        assert_eq!(added.refusal(), refusal);
        let edited = v
            .patch(Some(&v.admin), "links", &id, json!({ name: value }))
            .await;
        assert_eq!(edited.refusal(), refusal);
    }
    assert_eq!(
        v.get(ANYONE, LINKS).await.ok()["data"],
        json!([before["data"]])
    );
}

// scenario: gestionar-los-enlaces-generales / Sin administrar no se cambian los enlaces
#[tokio::test]
async fn only_an_admin_writes_links() {
    let v = Village::new().await;
    let id = v.link("Breve Historia").await;
    let before = v.get(ANYONE, LINKS).await.ok();
    for (who, refusal) in v.not_admins() {
        let added = v.post(who, LINKS, link("Mío")).await;
        assert_eq!(added.refusal(), refusal);
        for id in [id.clone(), LinkId::generate().to_string()] {
            let edited = v.patch(who, "links", &id, json!({ "name": "Mío" })).await;
            assert_eq!(edited.refusal(), refusal);
            let deleted = v.delete(who, &format!("{LINKS}/{id}")).await;
            assert_eq!(deleted.refusal(), refusal);
        }
    }
    assert_eq!(v.get(ANYONE, LINKS).await.ok(), before);
}

#[tokio::test]
async fn an_id_is_used_once() {
    let v = Village::new().await;
    let sent = link("Peña cultural");
    v.post(Some(&v.admin), LINKS, sent.clone()).await.ok();
    let again = v.post(Some(&v.admin), LINKS, sent).await;
    assert_eq!(again.refusal(), (409, "link-already-exists", "/data/id"));
}
