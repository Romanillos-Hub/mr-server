use super::CommentError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentState {
    /// Waiting for review. Only an admin knows that it exists.
    Pending,
    /// Everyone reads it.
    Approved,
}

impl CommentState {
    /// As stored and as the API writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
        }
    }
}

impl std::str::FromStr for CommentState {
    type Err = CommentError;

    fn from_str(name: &str) -> Result<Self, CommentError> {
        [Self::Pending, Self::Approved]
            .into_iter()
            .find(|state| state.as_str() == name)
            .ok_or_else(|| CommentError::infra(format!("unknown comment state {name:?}")))
    }
}
