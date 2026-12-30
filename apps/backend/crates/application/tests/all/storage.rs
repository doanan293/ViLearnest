//! Uploading and deleting files.

use std::{collections::HashSet, sync::Arc};

use backend_application::storage::{create_upload_url::CreateUploadUrl, delete_file::DeleteFile};
use backend_domain::{
    actor::{Actor, Role},
    storage::upload::{UploadInput, UploadPurpose},
};

use crate::{
    courses::actor,
    fakes::{
        FakeIds,
        profiles::{FakeFiles, FakeProfiles},
    },
};

#[tokio::test]
async fn two_uploads_of_one_file_get_different_keys() {
    let create = CreateUploadUrl::new(Arc::new(FakeFiles::default()), Arc::new(FakeIds::default()));
    let mut input = UploadInput {
        purpose: UploadPurpose::Avatar,
        filename: "me.png".to_owned(),
        content_type: "image/png".to_owned(),
        size: 1,
        user_id: None,
    };
    let learner = actor("an", Role::User);
    let first = create.execute(&learner, &input).await.unwrap();
    let second = create.execute(&learner, &input).await.unwrap();
    assert_eq!(first.key, "avatars/an/id-1-me.png");
    assert_eq!(first.url.path(), "/avatars/an/id-1-me.png");
    assert_ne!(first.key, second.key);
    input.purpose = UploadPurpose::CourseMedia;
    let error = create.execute(&learner, &input).await.unwrap_err();
    assert_eq!(error.code, "ADMIN_REQUIRED");
}

/// Tries to delete `key` when the current picture of `an` is `image`.
async fn delete(actor: &Actor, image: &str, key: &str) -> bool {
    let files = Arc::new(FakeFiles {
        used: HashSet::from(["uploads/shared.png".to_owned()]),
        ..FakeFiles::default()
    });
    let profiles = Arc::new(FakeProfiles::with(&[("an", Some(image)), ("bo", None)]));
    let result = DeleteFile::new(files.clone(), files.clone(), profiles)
        .execute(actor, key)
        .await;
    let is_deleted = *files.deleted.lock().unwrap() == [key];
    match result {
        Ok(()) => assert!(is_deleted),
        Err(error) => assert_eq!((error.code, is_deleted), ("FILE_NOT_YOURS", false)),
    }
    is_deleted
}

#[tokio::test]
async fn learners_delete_only_their_own_pictures() {
    let learner = actor("an", Role::User);
    assert!(delete(&learner, "", "avatars/an/1.png").await);
    assert!(delete(&learner, "uploads/me.png", "uploads/me.png").await);
    for (image, key) in [
        ("", "avatars/bo/1.png"),
        ("", "avatars/an-evil/1.png"),
        ("courses/1.png", "courses/1.png"),
        ("uploads/me.png", "uploads/other.png"),
        ("uploads/shared.png", "uploads/shared.png"),
    ] {
        assert!(!delete(&learner, image, key).await, "{key}");
    }
}

#[tokio::test]
async fn admins_delete_any_file() {
    let admin = actor("bo", Role::Admin);
    for key in ["avatars/an/1.png", "courses/1.png", "uploads/shared.png"] {
        assert!(delete(&admin, "", key).await, "{key}");
    }
}

#[tokio::test]
async fn a_file_without_a_name_never_reaches_the_storage() {
    for role in [Role::Admin, Role::User] {
        for key in ["", "  "] {
            let files = Arc::new(FakeFiles::default());
            let profiles = Arc::new(FakeProfiles::with(&[("an", None)]));
            let error = DeleteFile::new(files.clone(), files.clone(), profiles)
                .execute(&actor("an", role), key)
                .await
                .unwrap_err();
            assert_eq!(error.code, "VALIDATION_ERROR");
            assert!(files.deleted.lock().unwrap().is_empty());
        }
    }
}
