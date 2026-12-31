//! Browsing courses, and managing them as an admin.

pub mod create_chapter;
pub mod create_course;
pub mod create_lesson;
pub mod delete_chapter;
pub mod delete_course;
pub mod delete_lesson;
pub mod get_admin_course;
pub mod get_admin_lesson;
pub mod get_course;
pub mod list_admin_courses;
pub mod list_courses;
pub mod list_recent_courses;
pub mod reorder_chapters;
pub mod reorder_lessons;
pub mod update_course;
pub mod update_lesson;

use std::sync::Arc;

use backend_domain::{
    error::AppError,
    storage::{
        access::{file_missing, is_course_file},
        ports::{FileCleaner, FileStorage},
    },
};

/// The pictures and videos of courses, for the use cases that change or delete them.
#[derive(Clone)]
pub struct CourseFiles {
    storage: Arc<dyn FileStorage>,
    cleaner: Arc<dyn FileCleaner>,
}

impl CourseFiles {
    /// Needs the storage and a way to clear it.
    pub fn new(storage: Arc<dyn FileStorage>, cleaner: Arc<dyn FileCleaner>) -> Self {
        Self { storage, cleaner }
    }

    /// Refuses a new file that is gone: a page that was open for long may still name a file that
    /// was replaced and deleted in the meantime.
    async fn check_replacement(
        &self,
        old: Option<&String>,
        new: Option<&String>,
    ) -> Result<(), AppError> {
        match new.filter(|new| old != Some(new) && is_course_file(new)) {
            Some(key) if !self.storage.exists(key).await? => Err(file_missing()),
            _ => Ok(()),
        }
    }

    /// Deletes files that a course no longer has, unless another one shows them.
    async fn clean(&self, mut keys: Vec<String>) {
        keys.retain(|key| is_course_file(key));
        self.cleaner.clean(&keys).await;
    }
}
