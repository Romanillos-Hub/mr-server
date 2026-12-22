//! `api/openapi/comment.yaml` through the real router.
use std::time::Duration;

use axum::http::{Method, header::RETRY_AFTER};
use domain::{comment::CommentId, video::VideoId};
use serde_json::{Value, json};

use crate::village::{ANYONE, Village, comment};

const COMMENTS: &str = "/api/comments";
const PENDING: &str = "/api/comments?filter[state]=pending";
const NOT_FOUND: (u16, &str, &str) = (404, "comment-not-found", "");

/// "Lavadero", with a published comment by Ada and a pending one by Noa.
struct Lavadero {
    list: String,
    ada: String,
    noa: String,
}

async fn lavadero(v: &Village) -> Lavadero {
    let video = v.video("Lavadero", json!({})).await;
    Lavadero {
        list: format!("{COMMENTS}?filter[video]={video}"),
        ada: format!("{COMMENTS}/{}", v.approved_comment(&video, "Ada").await),
        noa: format!("{COMMENTS}/{}", v.comment(&video, "Noa").await),
    }
}

// scenario: enviar-un-comentario-sin-cuenta / Mi comentario queda pendiente
#[tokio::test]
async fn a_comment_sent_without_an_account_waits_for_review() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    let sent = comment(&video, "Ada", "Aquí lavaba mi abuela");
    let made = v.post(ANYONE, COMMENTS, sent.clone()).await;
    let path = format!("{COMMENTS}/{}", sent["data"]["id"].as_str().unwrap());
    assert_eq!(made.leads_to(), (201, path.as_str()));
    let made = made.ok();
    let attributes = &made["data"]["attributes"];
    assert_eq!(attributes["state"], "pending");
    assert_eq!(attributes["name"], "Ada");
    assert_eq!(attributes["text"], "Aquí lavaba mi abuela");
    assert_eq!(made["data"]["relationships"], sent["data"]["relationships"]);

    // Not even whoever sent it reads it back.
    assert_eq!(v.get(ANYONE, COMMENTS).await.ok()["data"], json!([]));
    assert_eq!(v.get(ANYONE, &path).await.refusal(), NOT_FOUND);
}

// scenario: enviar-un-comentario-sin-cuenta / No puedo enviar un comentario ya publicado
// scenario: enviar-un-comentario-sin-cuenta / Tampoco quien administra puede enviarlo ya publicado
#[tokio::test]
async fn nobody_sends_a_comment_that_is_already_approved() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    for who in [ANYONE, Some(&v.member), Some(&v.admin)] {
        for state in ["approved", "pending"] {
            let mut sent = comment(&video, "Ada", "Hola");
            sent["data"]["attributes"]["state"] = json!(state);
            let answer = v.post(who, COMMENTS, sent).await;
            let refusal = (403, "read-only-member", "/data/attributes/state");
            assert_eq!(answer.refusal(), refusal);
        }
    }
    let all = v.get(Some(&v.admin), COMMENTS).await.ok();
    assert_eq!(all["data"], json!([]), "nothing was kept");
    // An admin's own comment waits like any other.
    let sent = comment(&video, "Ada", "Hola");
    let made = v.post(Some(&v.admin), COMMENTS, sent).await.ok();
    assert_eq!(made["data"]["attributes"]["state"], "pending");
}

// scenario: enviar-un-comentario-sin-cuenta / Faltan datos obligatorios
// scenario: enviar-un-comentario-sin-cuenta / No puedo comentar un vídeo que no existe
// scenario: frenar-los-comentarios-abusivos / Solo espacios no cuenta como texto
#[tokio::test]
async fn a_comment_needs_a_name_a_text_and_a_video() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    let missing = VideoId::generate().to_string();
    let mut without_video = comment(&video, "Ada", "Hola");
    let data = without_video["data"].as_object_mut().unwrap();
    data.remove("relationships");
    for (sent, slug, at) in [
        (
            comment(&video, "", "Hola"),
            "comment-name-required",
            "/data/attributes/name",
        ),
        (
            comment(&video, "Ada", ""),
            "comment-text-required",
            "/data/attributes/text",
        ),
        (
            comment(&video, "Ada", " \n\t "),
            "comment-text-required",
            "/data/attributes/text",
        ),
        (
            comment(&missing, "Ada", "Hola"),
            "comment-video-unknown",
            "/data/relationships/video/data",
        ),
    ] {
        let answer = v.post(ANYONE, COMMENTS, sent).await;
        assert_eq!(answer.refusal(), (400, slug, at));
    }
    let answer = v.post(ANYONE, COMMENTS, without_video).await;
    assert_eq!(answer.refusal().1, "invalid-request");
    let all = v.get(Some(&v.admin), COMMENTS).await.ok();
    assert_eq!(all["data"], json!([]), "nothing was kept");
}

// scenario: enviar-un-comentario-sin-cuenta / Si lo envío dos veces, quedan dos pendientes
#[tokio::test]
async fn the_same_words_twice_are_two_comments() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    v.comment(&video, "Ada").await;
    v.comment(&video, "Ada").await;
    assert_eq!(
        v.each(Some(&v.admin), PENDING, "name").await,
        ["Ada", "Ada"]
    );

    let sent = comment(&video, "Ada", "Hola");
    v.post(ANYONE, COMMENTS, sent.clone()).await.ok();
    let again = v.post(ANYONE, COMMENTS, sent).await;
    assert_eq!(again.refusal(), (409, "comment-already-exists", "/data/id"));
}

// scenario: frenar-los-comentarios-abusivos / Límites de longitud
#[tokio::test]
async fn a_name_and_a_text_have_a_longest_length() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    let long = |letters| "ñ".repeat(letters);
    for (name, text, wrong) in [
        (long(50), "Hola".to_owned(), None),
        (
            long(51),
            "Hola".to_owned(),
            Some(("comment-name-too-long", "name", 50)),
        ),
        ("Ada".to_owned(), long(1000), None),
        (
            "Ada".to_owned(),
            long(1001),
            Some(("comment-text-too-long", "text", 1000)),
        ),
    ] {
        let answer = v
            .post(ANYONE, COMMENTS, comment(&video, &name, &text))
            .await;
        if let Some((slug, attribute, max)) = wrong {
            let at = format!("/data/attributes/{attribute}");
            assert_eq!(answer.refusal(), (400, slug, at.as_str()));
            assert_eq!(
                answer.body["errors"][0]["meta"]["max"], max,
                "{}",
                answer.body
            );
        } else {
            assert_eq!(answer.ok()["data"]["attributes"]["state"], "pending");
        }
    }
}

// scenario: frenar-los-comentarios-abusivos / El cuarto envío seguido se rechaza
// scenario: frenar-los-comentarios-abusivos / Llegar al límite no me impide leer
#[tokio::test]
async fn the_fourth_comment_in_a_row_is_refused() {
    let v = Village::with_limit(3, Duration::from_mins(3)).await;
    let video = v.video("Lavadero", json!({})).await;
    v.approved_comment(&video, "Ada").await;
    for _ in 0..2 {
        v.comment(&video, "Noa").await;
    }
    let send = async |from, who| {
        let sent = Some(comment(&video, "Noa", "Otro"));
        v.call_from(from, who, Method::POST, COMMENTS, sent).await
    };
    let (here, elsewhere) = ("203.0.113.1", "203.0.113.2");
    // Signing in is no way around it.
    for who in [ANYONE, Some(&v.member), Some(&v.admin)] {
        let fourth = send(here, who).await;
        assert_eq!(fourth.refusal().1, "rate-limited");
        assert_eq!(fourth.status, 429);
        let wait: u64 = fourth.headers[RETRY_AFTER]
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!((170..=180).contains(&wait), "{wait}");
    }
    let all = v.each(Some(&v.admin), COMMENTS, "name").await;
    assert_eq!(all.len(), 3, "the fourth was not kept");
    for _ in 0..10 {
        assert_eq!(v.each(ANYONE, COMMENTS, "name").await, ["Ada"]);
    }
    assert_eq!(send(elsewhere, ANYONE).await.status, 201);
}

/// Waits what the answer says, for real, under a limit that refills soon.
// scenario: frenar-los-comentarios-abusivos / Pasado el tiempo puedo volver a enviar
#[tokio::test]
async fn after_waiting_a_comment_is_received_again() {
    let v = Village::with_limit(3, Duration::from_secs(2)).await;
    let video = v.video("Lavadero", json!({})).await;
    let send = async || {
        let sent = comment(&video, "Noa", "Otro");
        v.post(ANYONE, COMMENTS, sent).await
    };
    // Three at once, and perhaps one more on a slow machine.
    let mut refused = send().await;
    for _ in 0..20 {
        if refused.status != 201 {
            break;
        }
        refused = send().await;
    }
    assert_eq!(refused.status, 429);
    let wait = refused.headers[RETRY_AFTER].to_str().unwrap();
    tokio::time::sleep(Duration::from_secs(wait.parse().unwrap())).await;
    let made = send().await.ok();
    assert_eq!(made["data"]["attributes"]["state"], "pending");
}

// scenario: frenar-los-comentarios-abusivos / El código que alguien escriba se ve como texto
#[tokio::test]
async fn markup_is_kept_as_the_text_it_is() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    let text = "<b>hola</b> <script>alert(1)</script>";
    let sent = comment(&video, "<i>Ada</i>", text);
    let made = v.post(ANYONE, COMMENTS, sent).await.ok();
    let id = made["data"]["id"].as_str().unwrap();
    v.act(Some(&v.admin), &format!("{COMMENTS}/{id}/approve"))
        .await
        .ok();
    assert_eq!(v.each(ANYONE, COMMENTS, "text").await, [text]);
    assert_eq!(v.each(ANYONE, COMMENTS, "name").await, ["<i>Ada</i>"]);
}

// scenario: leer-los-comentarios-publicados / Sin administrar solo veo los publicados
// scenario: ver-los-comentarios-pendientes / Sin administrar no hay lista de pendientes
#[tokio::test]
async fn nobody_but_an_admin_finds_a_pending_comment_in_a_list() {
    let v = Village::new().await;
    let l = lavadero(&v).await;
    for who in [ANYONE, Some(&v.member)] {
        for list in [COMMENTS, l.list.as_str()] {
            let body = v.get(who, list).await.ok();
            assert_eq!(body["data"].as_array().unwrap().len(), 1);
            assert_eq!(body["data"][0]["attributes"]["name"], "Ada");
            assert!(!body.to_string().contains("Noa"), "{body}");
        }
        // Whatever is asked for, and with nothing that tells there is more.
        for list in [
            PENDING.to_owned(),
            format!("{}&filter[state]=pending", l.list),
            format!("{PENDING}&page[size]=1&sort=-createdAt&include=video"),
        ] {
            let body = v.get(who, &list).await.ok();
            assert_eq!(body["data"], json!([]), "{list}");
            assert_eq!(body["links"]["next"], Value::Null, "{list}");
        }
        let one = v.get(who, &format!("{}&page[size]=1", l.list)).await.ok();
        assert_eq!(one["links"]["next"], Value::Null);
    }
}

// scenario: leer-los-comentarios-publicados / Pedir suelto un comentario pendiente es como pedir uno que no existe
// scenario: leer-los-comentarios-publicados / Después de que lo lea quien administra, sigue oculto para el resto
#[tokio::test]
async fn a_pending_comment_answers_like_one_that_does_not_exist() {
    let v = Village::new().await;
    let l = lavadero(&v).await;
    v.get(Some(&v.admin), &l.noa).await.ok();
    let nothing = format!("{COMMENTS}/{}", CommentId::generate());
    for who in [ANYONE, Some(&v.member)] {
        let pending = v.get(who, &l.noa).await;
        assert_eq!(pending.refusal(), NOT_FOUND);
        assert_eq!(pending.headers["cache-control"], "private, no-store");
        assert_eq!(v.get(who, &nothing).await.refusal(), NOT_FOUND);
        v.get(who, &l.ada).await.ok();
    }
}

// scenario: leer-los-comentarios-publicados / Quien administra ve los dos con su estado
// scenario: ver-los-comentarios-pendientes / Veo todos los comentarios con su estado
#[tokio::test]
async fn an_admin_sees_every_comment_with_its_state_and_its_video() {
    let v = Village::new().await;
    let l = lavadero(&v).await;
    let other = v.video("Fuente vieja", json!({})).await;
    v.comment(&other, "Eva").await;
    let admin = Some(&v.admin);
    assert_eq!(v.each(admin, &l.list, "name").await, ["Ada", "Noa"]);
    assert_eq!(
        v.each(admin, &l.list, "state").await,
        ["approved", "pending"]
    );

    let all = v.get(admin, "/api/comments?include=video").await.ok();
    assert_eq!(all["data"].as_array().unwrap().len(), 3);
    let last = &all["data"][2];
    assert_eq!(last["attributes"]["text"], "Aquí lavaba mi abuela");
    assert_eq!(last["relationships"]["video"]["data"]["id"], json!(other));
    let included = all["included"].as_array().unwrap();
    let mut titles: Vec<_> = included.iter().map(|x| &x["attributes"]["title"]).collect();
    titles.sort_by_key(|title| title.as_str());
    assert_eq!(titles, ["Fuente vieja", "Lavadero"], "each video once");
}

// scenario: leer-los-comentarios-publicados / Un vídeo sin comentarios publicados tiene la lista vacía
#[tokio::test]
async fn a_video_without_approved_comments_has_an_empty_list() {
    let v = Village::new().await;
    lavadero(&v).await;
    let video = v.video("Fuente vieja", json!({})).await;
    v.comment(&video, "Eva").await;
    for id in [video, VideoId::generate().to_string()] {
        let list = format!("{COMMENTS}?filter[video]={id}");
        assert_eq!(v.get(ANYONE, &list).await.ok()["data"], json!([]));
    }
}

// scenario: ver-los-comentarios-pendientes / Filtro los pendientes
// scenario: ver-los-comentarios-pendientes / Llego a todos los pendientes aunque sean muchos
// scenario: ver-los-comentarios-pendientes / Sin pendientes, se me dice
#[tokio::test]
async fn an_admin_reaches_every_pending_comment_oldest_first() {
    let v = Village::new().await;
    let video = v.video("Lavadero", json!({})).await;
    v.approved_comment(&video, "Ada").await;
    let admin = Some(&v.admin);
    assert_eq!(v.get(admin, PENDING).await.ok()["data"], json!([]));
    let mut expected = Vec::new();
    for n in 0..5 {
        v.comment(&video, &format!("Noa {n}")).await;
        expected.push(format!("Noa {n}"));
    }
    let (mut seen, mut next) = (Vec::new(), Some(format!("{PENDING}&page[size]=2")));
    while let Some(page) = next {
        seen.extend(v.each(admin, &page, "name").await);
        let links = &v.get(admin, &page).await.ok()["links"];
        next = links["next"].as_str().map(str::to_owned);
    }
    assert_eq!(seen, expected);
}

#[tokio::test]
async fn a_filter_that_makes_no_sense_is_refused() {
    let v = Village::new().await;
    for (query, at) in [
        ("filter[state]=hidden", "filter[state]"),
        ("filter[video]=lavadero", "filter[video]"),
        ("filter[name]=Ada", "filter[name]"),
        ("include=author", "include"),
        ("sort=name", "sort"),
    ] {
        let answer = v.get(ANYONE, &format!("{COMMENTS}?{query}")).await;
        assert_eq!(answer.refusal(), (400, "invalid-request", at));
    }
}

// scenario: publicar-o-retirar-un-comentario / Publico un comentario pendiente
// scenario: publicar-o-retirar-un-comentario / Retiro un comentario publicado
// scenario: publicar-o-retirar-un-comentario / Repetir la acción no cambia nada
#[tokio::test]
async fn an_admin_approves_and_unapproves_and_repeating_changes_nothing() {
    let v = Village::new().await;
    let l = lavadero(&v).await;
    let act = async |verb: &str| {
        v.tick();
        let path = format!("{}/{verb}", l.noa);
        v.act(Some(&v.admin), &path).await.ok()
    };
    let before = v.get(Some(&v.admin), &l.noa).await.ok();
    assert_eq!(act("unapprove").await, before);

    let approved = act("approve").await;
    assert_eq!(approved["data"]["attributes"]["state"], "approved");
    assert_eq!(act("approve").await, approved);
    assert_eq!(v.get(ANYONE, &l.noa).await.ok(), approved);
    assert_eq!(v.each(ANYONE, &l.list, "name").await, ["Ada", "Noa"]);

    let pending = act("unapprove").await;
    assert_eq!(pending["data"]["attributes"]["state"], "pending");
    assert_eq!(act("unapprove").await, pending);
    assert_eq!(v.get(ANYONE, &l.noa).await.refusal(), NOT_FOUND);
    assert_eq!(v.each(ANYONE, &l.list, "name").await, ["Ada"]);
}

// scenario: publicar-o-retirar-un-comentario / No puedo publicar un comentario borrado
// scenario: borrar-un-comentario / Borro un comentario en cualquier estado
// scenario: borrar-un-comentario / Borrar dos veces avisa de que ya no existe
#[tokio::test]
async fn a_deleted_comment_is_gone_whatever_its_state() {
    let v = Village::new().await;
    let l = lavadero(&v).await;
    let admin = Some(&v.admin);
    for path in [&l.ada, &l.noa] {
        assert_eq!(v.delete(admin, path).await.status, 204);
        assert_eq!(v.get(admin, path).await.refusal(), NOT_FOUND);
        assert_eq!(v.delete(admin, path).await.refusal(), NOT_FOUND);
        for verb in ["approve", "unapprove"] {
            let answer = v.act(admin, &format!("{path}/{verb}")).await;
            assert_eq!(answer.refusal(), NOT_FOUND);
        }
    }
    assert_eq!(v.get(admin, COMMENTS).await.ok()["data"], json!([]));
}

// scenario: publicar-o-retirar-un-comentario / Sin administrar no se publica ni se retira
// scenario: borrar-un-comentario / Sin administrar no se borra
#[tokio::test]
async fn only_an_admin_reviews_and_nobody_else_learns_what_exists() {
    let v = Village::new().await;
    let l = lavadero(&v).await;
    let before = v.get(Some(&v.admin), COMMENTS).await.ok();
    let nothing = format!("{COMMENTS}/{}", CommentId::generate());
    for (who, refusal) in v.not_admins() {
        for path in [&l.ada, &l.noa, &nothing] {
            for verb in ["approve", "unapprove"] {
                let answer = v.act(who, &format!("{path}/{verb}")).await;
                assert_eq!(answer.refusal(), refusal, "{verb}");
            }
            assert_eq!(v.delete(who, path).await.refusal(), refusal);
        }
    }
    assert_eq!(v.get(Some(&v.admin), COMMENTS).await.ok(), before);
}
