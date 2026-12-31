//! Uploading and deleting files.

use std::{collections::HashSet, sync::Arc};

use backend_application::storage::{create_upload_url::CreateUploadUrl, delete_file::DeleteFile};
use backend_domain::{
    actor::{Actor, Role},
    ports::Clock,
    storage::upload::{
        MAX_LEARNER_UPLOADS, UNSAVED_KEPT_FOR, UPLOADS_COUNTED_FOR, UploadInput, UploadPurpose,
    },
};

use crate::{
    courses::actor,
    fakes::{
        FakeClock, FakeIds,
        profiles::{FakeFiles, FakeProfiles},
    },
};

fn uploads() -> (CreateUploadUrl, Arc<FakeFiles>, Arc<FakeClock>) {
    let files = Arc::new(FakeFiles::default());
    let clock = Arc::new(FakeClock::new());
    let ids = Arc::new(FakeIds::default());
    let create = CreateUploadUrl::new(
        files.clone(),
        files.clone(),
        files.clone(),
        ids,
        clock.clone(),
    );
    (create, files, clock)
}

fn picture() -> UploadInput {
    UploadInput {
        purpose: UploadPurpose::Avatar,
        filename: "me.png".to_owned(),
        content_type: "image/png".to_owned(),
        size: 1,
        user_id: None,
    }
}

#[tokio::test]
async fn a_learner_has_a_number_of_uploads_a_day_and_an_admin_has_no_limit() {
    let (create, _, clock) = uploads();
    let learner = actor("an", Role::User);
    let admin = actor("bo", Role::Admin);
    for _ in 0..MAX_LEARNER_UPLOADS {
        create.execute(&learner, &picture()).await.unwrap();
        create.execute(&admin, &picture()).await.unwrap();
    }
    let error = create.execute(&learner, &picture()).await.unwrap_err();
    assert_eq!(error.code, "TOO_MANY_UPLOADS");
    assert!(create.execute(&admin, &picture()).await.is_ok());
    let other = actor("chi", Role::User);
    assert!(create.execute(&other, &picture()).await.is_ok());
    clock.advance(UPLOADS_COUNTED_FOR);
    assert!(create.execute(&learner, &picture()).await.is_ok());
}

#[tokio::test]
async fn an_upload_clears_away_files_that_were_not_saved_for_long() {
    let (create, files, clock) = uploads();
    let learner = actor("an", Role::User);
    create.execute(&learner, &picture()).await.unwrap();
    let moment = *files.unsaved_before.lock().unwrap();
    assert_eq!(moment, Some(clock.now() - UNSAVED_KEPT_FOR));
}

#[tokio::test]
async fn two_uploads_of_one_file_get_different_keys() {
    let (create, _, _) = uploads();
    let mut input = picture();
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

/// Tries to delete `key` when the current picture of `an` is `image`. Returns the code of the answer.
async fn delete(actor: &Actor, image: &str, key: &str) -> &'static str {
    let files = Arc::new(FakeFiles {
        used: HashSet::from(["uploads/shared.png".to_owned()]),
        ..FakeFiles::default()
    });
    let profiles = Arc::new(FakeProfiles::with(&[("an", Some(image)), ("bo", None)]));
    let result = DeleteFile::new(files.clone(), files.clone(), profiles)
        .execute(actor, key)
        .await;
    let is_deleted = *files.deleted.lock().unwrap() == [key];
    assert_eq!(is_deleted, result.is_ok());
    result.map_or_else(|error| error.code, |()| "OK")
}

#[tokio::test]
async fn learners_delete_only_their_own_pictures() {
    let learner = actor("an", Role::User);
    for (image, key) in [
        ("", "avatars/an/1.png"),
        ("uploads/me.png", "uploads/me.png"),
    ] {
        assert_eq!(delete(&learner, image, key).await, "OK", "{key}");
    }
    for (image, key) in [
        ("", "avatars/bo/1.png"),
        ("", "avatars/an-evil/1.png"),
        ("courses/1.png", "courses/1.png"),
        ("uploads/me.png", "uploads/other.png"),
    ] {
        let code = delete(&learner, image, key).await;
        assert_eq!(code, "FILE_NOT_YOURS", "{key}");
    }
    let shared = "uploads/shared.png";
    assert_eq!(delete(&learner, shared, shared).await, "FILE_IN_USE");
}

#[tokio::test]
async fn admins_delete_any_file_that_is_not_in_use() {
    let admin = actor("bo", Role::Admin);
    for key in ["avatars/an/1.png", "courses/1.png"] {
        assert_eq!(delete(&admin, "", key).await, "OK", "{key}");
    }
    let used = delete(&admin, "", "uploads/shared.png").await;
    assert_eq!(used, "FILE_IN_USE");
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
