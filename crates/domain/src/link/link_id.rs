use crate::old_id::uuid_from_old_id;

common::prefixed_id! {
    /// Chosen by the client.
    pub struct LinkId("link");
}

impl LinkId {
    /// The id of an item that came from the old API, from the one it had
    /// there. `None` if that is not an old id.
    pub fn from_old_id(old_id: &str) -> Option<Self> {
        uuid_from_old_id("link", old_id).map(Self::from_uuid)
    }
}
