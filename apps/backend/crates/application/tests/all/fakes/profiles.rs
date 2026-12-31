//! Users with profiles, and files, in memory.

use std::{collections::HashSet, sync::Mutex};

use async_trait::async_trait;
use backend_domain::{
    actor::Role,
    error::AppError,
    ids::UserId,
    profiles::{
        ports::ProfileRepository,
        profile::{ProfileUpdate, UserProfile},
    },
    storage::{
        ports::{FileCleaner, FileStorage, StorageUsage, UploadLog},
        upload::{UploadPlan, UploadRecord},
    },
};
use time::OffsetDateTime;
use url::Url;

/// Users in the order in which they were added.
#[derive(Default)]
pub(crate) struct FakeProfiles(Mutex<Vec<UserProfile>>);

impl FakeProfiles {
    pub(crate) fn with(users: &[(&str, Option<&str>)]) -> Self {
        let users = users.iter().map(|&(id, image)| UserProfile {
            id: UserId::new(id),
            name: id.to_owned(),
            email: format!("{id}@example.com"),
            image: image.map(str::to_owned),
            role: Role::User,
            created_at: OffsetDateTime::UNIX_EPOCH,
            profile: None,
        });
        Self(Mutex::new(users.collect()))
    }
}

#[async_trait]
impl ProfileRepository for FakeProfiles {
    async fn list(&self) -> Result<Vec<UserProfile>, AppError> {
        Ok(self.0.lock().unwrap().clone())
    }

    async fn find(&self, id: &UserId) -> Result<Option<UserProfile>, AppError> {
        let users = self.0.lock().unwrap();
        Ok(users.iter().find(|user| user.id == *id).cloned())
    }

    async fn update(&self, id: &UserId, update: &ProfileUpdate) -> Result<bool, AppError> {
        let mut users = self.0.lock().unwrap();
        let Some(user) = users.iter_mut().find(|user| user.id == *id) else {
            return Ok(false);
        };
        user.name.clone_from(&update.name);
        user.image.clone_from(&update.image);
        user.profile = Some(update.profile.clone());
        Ok(true)
    }
}

/// Remembers what was uploaded and deleted. `used` are the files of courses, `missing` those that are gone.
#[derive(Default)]
pub(crate) struct FakeFiles {
    pub(crate) used: HashSet<String>,
    pub(crate) missing: HashSet<String>,
    pub(crate) deleted: Mutex<Vec<String>>,
    pub(crate) uploads: Mutex<Vec<UploadRecord>>,
    pub(crate) unsaved_before: Mutex<Option<OffsetDateTime>>,
}

#[async_trait]
impl FileStorage for FakeFiles {
    async fn sign_upload(&self, plan: &UploadPlan) -> Result<Url, AppError> {
        Url::parse(&format!("https://files.example/{}", plan.key)).map_err(AppError::internal)
    }

    async fn exists(&self, key: &str) -> Result<bool, AppError> {
        Ok(!self.missing.contains(key))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.deleted.lock().unwrap().push(key.to_owned());
        Ok(())
    }
}

#[async_trait]
impl StorageUsage for FakeFiles {
    async fn is_used_by_course_or_lesson(&self, key: &str) -> Result<bool, AppError> {
        Ok(self.used.contains(key))
    }

    async fn is_picture_of_user(&self, _: &str) -> Result<bool, AppError> {
        Ok(false)
    }
}

#[async_trait]
impl UploadLog for FakeFiles {
    async fn record(&self, upload: &UploadRecord) -> Result<bool, AppError> {
        let mut uploads = self.uploads.lock().unwrap();
        let has_room = upload.quota.is_none_or(|quota| {
            let recent = uploads
                .iter()
                .filter(|old| old.user == upload.user && old.at > upload.at - quota.period);
            i64::try_from(recent.count()).unwrap() < quota.max
        });
        if has_room {
            uploads.push(upload.clone());
        }
        Ok(has_room)
    }

    async fn oldest_before(&self, _: OffsetDateTime, _: i64) -> Result<Vec<String>, AppError> {
        Ok(Vec::new())
    }

    async fn forget(&self, _: &str) -> Result<(), AppError> {
        Ok(())
    }
}

#[async_trait]
impl FileCleaner for FakeFiles {
    async fn clean(&self, keys: &[String]) {
        self.deleted.lock().unwrap().extend_from_slice(keys);
    }

    async fn clean_unsaved(&self, moment: OffsetDateTime) {
        *self.unsaved_before.lock().unwrap() = Some(moment);
    }
}
