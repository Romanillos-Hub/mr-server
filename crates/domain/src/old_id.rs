//! The ids that videos and links had in the API this server replaced: 24
//! hexadecimal digits. An imported item's UUID is made from its old address,
//! so an old address finds its item with nothing stored for it.
use uuid::Uuid;

/// Part of the formula, wherever the server is now: another text here and
/// every old address stops working.
const OLD_API: &str = "https://api.romanillos.net";

/// UUID v5 of the old address in the standard URL namespace. `None` if it is
/// not an old id.
pub(crate) fn uuid_from_old_id(collection: &str, old_id: &str) -> Option<Uuid> {
    let is_old = old_id.len() == 24 && old_id.bytes().all(|b| b.is_ascii_hexdigit());
    is_old.then(|| {
        // The old API read capitals too.
        let old_id = old_id.to_ascii_lowercase();
        let address = format!("{OLD_API}/{collection}/{old_id}");
        Uuid::new_v5(&Uuid::NAMESPACE_URL, address.as_bytes())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made with Python: `uuid.uuid5(uuid.NAMESPACE_URL, address)`. The
    /// import may be written in any language, and must agree.
    #[test]
    fn it_is_the_standard_uuid_of_the_old_address() {
        for (collection, uuid) in [
            ("video", "af63716a-5667-539d-8fef-835e59070f1b"),
            ("link", "3f424272-b6d9-5a54-a1e2-70cee49fdcbc"),
        ] {
            for old_id in ["69cf954f55998a1d94caca2c", "69CF954F55998A1D94CACA2C"] {
                let made = uuid_from_old_id(collection, old_id).unwrap();
                assert_eq!(made.to_string(), uuid);
            }
        }
    }

    #[test]
    fn anything_else_is_not_an_old_id() {
        for text in [
            "",
            "codigo-lavadero",
            "af93c5c0-9ced-44fc-a0dc-db2bb70598a2",
            "69cf954f55998a1d94caca2",
            "69cf954f55998a1d94caca2g",
        ] {
            assert_eq!(uuid_from_old_id("video", text), None, "{text}");
        }
    }
}
