//! Whose files are whose.

use crate::{error::AppError, ids::UserId};

/// Whether `key` is directly in the folder of the user's own pictures.
#[must_use]
pub fn is_own_avatar(key: &str, user: &UserId) -> bool {
    key.strip_prefix("avatars/")
        .and_then(|rest| rest.strip_prefix(user.as_str()))
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|name| !name.is_empty() && !name.contains('/'))
}

/// Whether `key` comes from the time when all files shared one folder.
#[must_use]
pub fn is_legacy_upload(key: &str) -> bool {
    key.starts_with("uploads/")
}

/// Whether `key` was uploaded for a course.
#[must_use]
pub fn is_course_file(key: &str) -> bool {
    key.starts_with("courses/") || is_legacy_upload(key)
}

/// Checks a new profile picture. Otherwise somebody could claim a course file as their picture and
/// then delete it.
///
/// # Errors
///
/// `AVATAR_NOT_ALLOWED` unless it is nothing, the picture they have now, or one of their own.
pub fn check_avatar(
    next: Option<&str>,
    current: Option<&str>,
    target: &UserId,
) -> Result<(), AppError> {
    match next {
        Some(key) if next != current && !is_own_avatar(key, target) => {
            Err(AppError::invalid_input(
                "AVATAR_NOT_ALLOWED",
                "Upload the picture as an avatar first",
            ))
        }
        _ => Ok(()),
    }
}

/// The file belongs to somebody else, or to a course.
#[must_use]
pub fn file_not_yours() -> AppError {
    AppError::forbidden("FILE_NOT_YOURS", "This file is not yours to delete")
}

/// Somebody deleted the file after the page was opened.
#[must_use]
pub fn file_missing() -> AppError {
    AppError::invalid_input("FILE_MISSING", "This file is gone. Upload it again")
}

/// A course or lesson still shows the file.
#[must_use]
pub fn file_in_use() -> AppError {
    AppError::conflict("FILE_IN_USE", "A course or lesson still uses this file")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_directly_in_the_own_folder_are_own() {
        let user = UserId::new("u1");
        assert!(is_own_avatar("avatars/u1/a.png", &user));
        for key in [
            "avatars/u1/",
            "avatars/u1",
            "avatars/u2/a.png",
            "avatars/u1-evil/a.png",
            "avatars/u1/../u2/a.png",
            "/avatars/u1/a.png",
            "courses/a.png",
            "uploads/a.png",
            "",
        ] {
            assert!(!is_own_avatar(key, &user), "{key}");
        }
    }

    #[test]
    fn a_picture_is_kept_removed_or_ones_own() {
        let user = UserId::new("u1");
        let google = Some("https://lh3.example/a");
        for (next, current) in [
            (None, google),
            (google, google),
            (Some("uploads/old.png"), Some("uploads/old.png")),
            (Some("avatars/u1/a.png"), google),
        ] {
            assert!(check_avatar(next, current, &user).is_ok(), "{next:?}");
        }
        for next in [
            "courses/a.png",
            "avatars/u2/a.png",
            "uploads/other.png",
            "https://x.example/",
        ] {
            let error = check_avatar(Some(next), google, &user).unwrap_err();
            assert_eq!(error.code, "AVATAR_NOT_ALLOWED", "{next}");
        }
    }
}
