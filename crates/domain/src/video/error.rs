//! What can go wrong with a video.
use common::error::as_param;

use super::{Latitude, Longitude, QrCode, VideoDescription, VideoTitle};
use crate::{AdminsOnly, BoxError, DomainError, ErrorKind};

#[derive(Debug, thiserror::Error)]
pub enum VideoError {
    #[error("a video needs a title")]
    TitleRequired,
    #[error("the title can have at most {max} characters", max = VideoTitle::MAX_CHARS)]
    TitleTooLong,
    #[error("a video needs a description")]
    DescriptionRequired,
    #[error("the description can have at most {max} characters", max = VideoDescription::MAX_CHARS)]
    DescriptionTooLong,
    #[error("a latitude goes from -{max} to {max}", max = Latitude::MAX)]
    LatitudeInvalid,
    #[error("a longitude goes from -{max} to {max}", max = Longitude::MAX)]
    LongitudeInvalid,
    #[error("a QR code has at most {max} letters, digits, - and _", max = QrCode::MAX_CHARS)]
    QrCodeInvalid,
    #[error("another video has this QR code")]
    QrCodeTaken,
    /// The place, from 0, of the one that repeats an address.
    #[error("two links of the video go to the same address")]
    LinkRepeated(usize),
    #[error("a video with this id already exists")]
    AlreadyExists,
    #[error("video not found")]
    NotFound,
    #[error("only an administrator can do this")]
    AdminsOnly,
    /// Infrastructure failure surfaced by an adapter. Never built in the domain.
    #[error("infrastructure failure")]
    Infra(#[source] BoxError),
}

impl DomainError for VideoError {
    fn slug(&self) -> &'static str {
        match self {
            Self::TitleRequired => "video-title-required",
            Self::TitleTooLong => "video-title-too-long",
            Self::DescriptionRequired => "video-description-required",
            Self::DescriptionTooLong => "video-description-too-long",
            Self::LatitudeInvalid => "video-latitude-invalid",
            Self::LongitudeInvalid => "video-longitude-invalid",
            Self::QrCodeInvalid => "video-qr-code-invalid",
            Self::QrCodeTaken => "video-qr-code-taken",
            Self::LinkRepeated(_) => "video-link-repeated",
            Self::AlreadyExists => "video-already-exists",
            Self::NotFound => "video-not-found",
            Self::AdminsOnly => "admins-only",
            Self::Infra(_) => "internal-error",
        }
    }

    fn params(&self) -> Vec<(&'static str, i64)> {
        match self {
            Self::TitleTooLong => vec![("max", as_param(VideoTitle::MAX_CHARS))],
            Self::DescriptionTooLong => vec![("max", as_param(VideoDescription::MAX_CHARS))],
            Self::LatitudeInvalid => vec![
                ("min", -i64::from(Latitude::MAX)),
                ("max", Latitude::MAX.into()),
            ],
            Self::LongitudeInvalid => vec![
                ("min", -i64::from(Longitude::MAX)),
                ("max", Longitude::MAX.into()),
            ],
            Self::QrCodeInvalid => vec![("max", as_param(QrCode::MAX_CHARS))],
            _ => vec![],
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::TitleRequired
            | Self::TitleTooLong
            | Self::DescriptionRequired
            | Self::DescriptionTooLong
            | Self::LatitudeInvalid
            | Self::LongitudeInvalid
            | Self::QrCodeInvalid
            | Self::LinkRepeated(_) => ErrorKind::IncorrectInput,
            Self::QrCodeTaken | Self::AlreadyExists => ErrorKind::Conflict,
            Self::NotFound => ErrorKind::NotFound,
            Self::AdminsOnly => ErrorKind::Forbidden,
            Self::Infra(_) => ErrorKind::Internal,
        }
    }
}

impl From<AdminsOnly> for VideoError {
    fn from(_: AdminsOnly) -> Self {
        Self::AdminsOnly
    }
}

impl VideoError {
    pub fn infra(e: impl Into<BoxError>) -> Self {
        Self::Infra(e.into())
    }
}
