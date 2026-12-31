//! What may be uploaded, and where it is stored.

use time::{Duration, OffsetDateTime};

use crate::{
    actor::{Actor, Role},
    error::AppError,
    ids::UserId,
};

/// Bytes in a megabyte.
const MEGABYTE: u64 = 1024 * 1024;
/// Largest picture.
const MAX_IMAGE_BYTES: u64 = 5 * MEGABYTE;
/// Largest video.
const MAX_VIDEO_BYTES: u64 = 5000 * MEGABYTE;
/// Longest readable part of a key.
const MAX_STEM: usize = 60;

/// How many files a learner may upload in `UPLOADS_COUNTED_FOR`. Admins have no limit.
pub const MAX_LEARNER_UPLOADS: i64 = 30;
/// See `MAX_LEARNER_UPLOADS`.
pub const UPLOADS_COUNTED_FOR: Duration = Duration::days(1);
/// How long a file waits for its form to be saved. A form may stay open for days.
pub const UNSAVED_KEPT_FOR: Duration = Duration::days(7);

/// What a file is for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UploadPurpose {
    /// The picture of a user.
    Avatar,
    /// A picture or video of a course.
    CourseMedia,
}

/// A file that somebody wants to upload.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadInput {
    /// What it is for.
    pub purpose: UploadPurpose,
    /// Its name on the user's computer.
    pub filename: String,
    /// Its type, such as `image/png`.
    pub content_type: String,
    /// Its size in bytes.
    pub size: u64,
    /// Whose avatar it is, when an admin uploads it for somebody.
    pub user_id: Option<UserId>,
}

/// An upload that is allowed. The storage accepts exactly this type and size.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadPlan {
    /// Where the file goes.
    pub key: String,
    /// Its type.
    pub content_type: &'static str,
    /// Its size in bytes.
    pub size: u64,
}

/// How much somebody may upload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UploadQuota {
    /// So many files,
    pub max: i64,
    /// in so much time.
    pub period: Duration,
}

/// An upload to remember.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UploadRecord {
    /// Where the file goes.
    pub key: String,
    /// Who sends it.
    pub user: UserId,
    /// When it was allowed.
    pub at: OffsetDateTime,
    /// None for somebody without a limit.
    pub quota: Option<UploadQuota>,
}

impl UploadRecord {
    /// The upload of `key` by `actor` at the moment `at`.
    #[must_use]
    pub fn new(actor: &Actor, key: &str, at: OffsetDateTime) -> Self {
        let quota = match actor.role {
            Role::Admin => None,
            Role::User => Some(UploadQuota {
                max: MAX_LEARNER_UPLOADS,
                period: UPLOADS_COUNTED_FOR,
            }),
        };
        Self {
            key: key.to_owned(),
            user: actor.user_id.clone(),
            at,
            quota,
        }
    }
}

/// A learner used up their uploads.
#[must_use]
pub fn too_many_uploads() -> AppError {
    let detail = "You uploaded many files today. Try again tomorrow";
    AppError::rate_limited("TOO_MANY_UPLOADS", detail)
}

struct FileType {
    content_type: &'static str,
    extension: &'static str,
    is_video: bool,
}

/// No SVG: it can hold scripts.
const FILE_TYPES: [FileType; 9] = [
    image("image/png", "png"),
    image("image/jpeg", "jpg"),
    image("image/webp", "webp"),
    image("image/gif", "gif"),
    image("image/avif", "avif"),
    video("video/mp4", "mp4"),
    video("video/webm", "webm"),
    video("video/ogg", "ogv"),
    video("video/quicktime", "mov"),
];

const fn image(content_type: &'static str, extension: &'static str) -> FileType {
    FileType {
        content_type,
        extension,
        is_video: false,
    }
}

const fn video(content_type: &'static str, extension: &'static str) -> FileType {
    FileType {
        content_type,
        extension,
        is_video: true,
    }
}

/// Decides whether and where `actor` may upload a file. `id` makes the key unique.
///
/// # Errors
///
/// `ADMIN_REQUIRED`, `FILE_TYPE_NOT_ALLOWED`, `FILE_TOO_LARGE` or `FILE_EMPTY`.
pub fn plan_upload(actor: &Actor, input: &UploadInput, id: &str) -> Result<UploadPlan, AppError> {
    let folder = match input.purpose {
        UploadPurpose::Avatar => {
            let owner = input.user_id.as_ref().unwrap_or(&actor.user_id);
            actor.require_self_or_admin(owner)?;
            format!("avatars/{owner}")
        }
        UploadPurpose::CourseMedia => {
            actor.require_admin()?;
            "courses".to_owned()
        }
    };
    let file_type = FILE_TYPES
        .iter()
        .find(|file_type| file_type.content_type == input.content_type)
        .filter(|file_type| input.purpose == UploadPurpose::CourseMedia || !file_type.is_video)
        .ok_or_else(|| {
            let detail = "This type of file cannot be uploaded here";
            AppError::invalid_input("FILE_TYPE_NOT_ALLOWED", detail)
        })?;
    let max = if file_type.is_video {
        MAX_VIDEO_BYTES
    } else {
        MAX_IMAGE_BYTES
    };
    if input.size > max {
        let detail = format!("The file can have at most {} MB", max / MEGABYTE);
        return Err(AppError::invalid_input("FILE_TOO_LARGE", detail));
    }
    if input.size == 0 {
        return Err(AppError::invalid_input("FILE_EMPTY", "The file is empty"));
    }
    let stem = readable_stem(&input.filename);
    Ok(UploadPlan {
        key: format!("{folder}/{id}{stem}.{}", file_type.extension),
        content_type: file_type.content_type,
        size: input.size,
    })
}

/// `-my-holiday` for `My holiday!.png`, so a person can recognise the file.
fn readable_stem(filename: &str) -> String {
    let stem = filename.rsplit_once('.').map_or(filename, |(stem, _)| stem);
    let words = stem.split(|c: char| !c.is_ascii_alphanumeric());
    let mut readable = String::new();
    for word in words.filter(|word| !word.is_empty()) {
        readable.push('-');
        readable.push_str(&word.to_ascii_lowercase());
    }
    readable.truncate(MAX_STEM);
    readable
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor(role: Role) -> Actor {
        Actor {
            user_id: UserId::new("u1"),
            role,
        }
    }

    fn input(purpose: UploadPurpose, content_type: &str, size: u64) -> UploadInput {
        UploadInput {
            purpose,
            filename: "My photo.PNG".to_owned(),
            content_type: content_type.to_owned(),
            size,
            user_id: None,
        }
    }

    fn code(actor: &Actor, input: &UploadInput) -> &'static str {
        plan_upload(actor, input, "id").map_or_else(|error| error.code, |_| "OK")
    }

    #[test]
    fn learners_upload_small_pictures_to_their_own_folder() {
        let learner = actor(Role::User);
        let avatar = |content_type, size| input(UploadPurpose::Avatar, content_type, size);
        let plan = plan_upload(&learner, &avatar("image/png", 5_242_880), "id").unwrap();
        assert_eq!(plan.key, "avatars/u1/id-my-photo.png");
        assert_eq!((plan.content_type, plan.size), ("image/png", 5_242_880));
        assert_eq!(
            code(&learner, &avatar("image/png", 5_242_881)),
            "FILE_TOO_LARGE"
        );
        assert_eq!(code(&learner, &avatar("image/png", 0)), "FILE_EMPTY");
        for content_type in [
            "video/mp4",
            "image/svg+xml",
            "text/html",
            "image/png; x",
            "",
        ] {
            assert_eq!(
                code(&learner, &avatar(content_type, 1)),
                "FILE_TYPE_NOT_ALLOWED"
            );
        }
    }

    #[test]
    fn learners_upload_nothing_else() {
        let learner = actor(Role::User);
        let media = input(UploadPurpose::CourseMedia, "image/png", 1);
        assert_eq!(code(&learner, &media), "ADMIN_REQUIRED");
        let mut other = input(UploadPurpose::Avatar, "image/png", 1);
        other.user_id = Some(UserId::new("u2"));
        assert_eq!(code(&learner, &other), "ADMIN_REQUIRED");
        assert_eq!(
            plan_upload(&actor(Role::Admin), &other, "id").unwrap().key,
            "avatars/u2/id-my-photo.png"
        );
        other.user_id = Some(UserId::new("u1"));
        assert_eq!(code(&learner, &other), "OK");
    }

    #[test]
    fn admins_upload_course_files() {
        let admin = actor(Role::Admin);
        let media = |content_type, size| input(UploadPurpose::CourseMedia, content_type, size);
        let plan = plan_upload(&admin, &media("video/mp4", 5_242_880_000), "id").unwrap();
        assert_eq!(plan.key, "courses/id-my-photo.mp4");
        assert_eq!(
            code(&admin, &media("video/mp4", 5_242_880_001)),
            "FILE_TOO_LARGE"
        );
        assert_eq!(
            code(&admin, &media("image/webp", 5_242_881)),
            "FILE_TOO_LARGE"
        );
    }

    #[test]
    fn a_strange_name_makes_a_plain_key() {
        for (filename, expected) in [
            ("../Ảnh bìa / 1.png", "avatars/u1/id-nh-b-a-1.png"),
            ("evil.html", "avatars/u1/id-evil.png"),
            ("ảảả", "avatars/u1/id.png"),
            ("", "avatars/u1/id.png"),
        ] {
            let mut input = input(UploadPurpose::Avatar, "image/png", 1);
            input.filename = filename.to_owned();
            assert_eq!(
                plan_upload(&actor(Role::User), &input, "id").unwrap().key,
                expected
            );
        }
        assert_eq!(readable_stem(&"a".repeat(500)).len(), MAX_STEM);
    }
}
