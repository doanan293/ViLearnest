//! Profiles of users.

use std::sync::Arc;

use backend_application::profiles::{
    get_profile::GetProfile, list_users::ListUsers, update_profile::UpdateProfile,
};
use backend_domain::{
    actor::Role,
    error::AppError,
    ids::UserId,
    profiles::profile::{ProfileInput, UserProfile},
};

use crate::{
    courses::actor,
    fakes::{
        FakeClock,
        profiles::{FakeFiles, FakeProfiles},
    },
};

const GOOGLE: &str = "https://lh3.example/an";

fn users() -> Arc<FakeProfiles> {
    Arc::new(FakeProfiles::with(&[("an", Some(GOOGLE)), ("bo", None)]))
}

async fn update(
    users: &Arc<FakeProfiles>,
    who: (&str, Role),
    target: &str,
    image: Option<&str>,
) -> Result<UserProfile, AppError> {
    update_and_clear(users, &Arc::default(), who, target, image).await
}

async fn update_and_clear(
    users: &Arc<FakeProfiles>,
    files: &Arc<FakeFiles>,
    who: (&str, Role),
    target: &str,
    image: Option<&str>,
) -> Result<UserProfile, AppError> {
    let input = ProfileInput {
        name: " New name ".to_owned(),
        image: image.map(str::to_owned),
        ..ProfileInput::default()
    };
    UpdateProfile::new(users.clone(), Arc::new(FakeClock::new()), files.clone())
        .execute(&actor(who.0, who.1), &UserId::new(target), input)
        .await
}

#[tokio::test]
async fn people_edit_their_own_profile_and_admins_any() {
    let users = users();
    let own = update(&users, ("an", Role::User), "an", Some("avatars/an/1.png"))
        .await
        .unwrap();
    assert_eq!(
        (own.name.as_str(), own.image.as_deref()),
        ("New name", Some("avatars/an/1.png"))
    );
    assert!(own.profile.is_some());
    let by_admin = update(&users, ("bo", Role::Admin), "an", Some("avatars/an/2.png")).await;
    assert_eq!(by_admin.unwrap().image.as_deref(), Some("avatars/an/2.png"));
    let error = update(&users, ("bo", Role::User), "an", None)
        .await
        .unwrap_err();
    assert_eq!(error.code, "ADMIN_REQUIRED");
    let error = update(&users, ("bo", Role::Admin), "nobody", None)
        .await
        .unwrap_err();
    assert_eq!(error.code, "USER_NOT_FOUND");
}

#[tokio::test]
async fn an_own_picture_is_deleted_when_it_is_replaced_or_removed() {
    let (users, files) = (users(), Arc::<FakeFiles>::default());
    for image in [
        Some("avatars/an/1.png"),
        Some("avatars/an/1.png"),
        Some("avatars/an/2.png"),
        None,
    ] {
        update_and_clear(&users, &files, ("an", Role::User), "an", image)
            .await
            .unwrap();
    }
    // The picture from Google is not ours.
    let expected = ["avatars/an/1.png", "avatars/an/2.png"];
    assert_eq!(*files.deleted.lock().unwrap(), expected);
}

#[tokio::test]
async fn a_picture_must_belong_to_the_edited_user() {
    let users = users();
    assert!(
        update(&users, ("an", Role::User), "an", Some(GOOGLE))
            .await
            .is_ok()
    );
    for (who, target) in [(("an", Role::User), "an"), (("bo", Role::Admin), "an")] {
        for image in ["courses/a.png", "avatars/bo/1.png", "uploads/a.png"] {
            let error = update(&users, who, target, Some(image)).await.unwrap_err();
            assert_eq!(error.code, "AVATAR_NOT_ALLOWED", "{image}");
        }
    }
    assert_eq!(
        update(&users, ("an", Role::User), "an", None)
            .await
            .unwrap()
            .image,
        None
    );
}

#[tokio::test]
async fn only_admins_look_at_others() {
    let users = users();
    let get = GetProfile::new(users.clone());
    let list = ListUsers::new(users);
    let (learner, admin) = (actor("an", Role::User), actor("bo", Role::Admin));
    let (an, bo) = (UserId::new("an"), UserId::new("bo"));
    let own = get.execute(&learner, &an).await.unwrap();
    assert_eq!((own.email.as_str(), own.profile), ("an@example.com", None));
    assert!(get.execute(&admin, &an).await.is_ok());
    assert_eq!(
        get.execute(&learner, &bo).await.unwrap_err().code,
        "ADMIN_REQUIRED"
    );
    assert_eq!(
        list.execute(&learner).await.unwrap_err().code,
        "ADMIN_REQUIRED"
    );
    assert_eq!(list.execute(&admin).await.unwrap().len(), 2);
}
