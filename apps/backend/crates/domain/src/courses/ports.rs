//! What the course rules need from the outside.

use async_trait::async_trait;

use super::{
    course::{Course, CourseDraft, CourseOutline, Lesson, LessonChanges, NewCourse},
    ordering::OrderItem,
};
use crate::{
    error::AppError,
    ids::{ChapterId, CourseId, LessonId},
    locale::LocalizedText,
};

/// Reads courses.
#[async_trait]
pub trait CourseReader: Send + Sync {
    /// Published courses, newest first.
    async fn list_published(&self) -> Result<Vec<Course>, AppError>;

    /// All courses, newest first.
    async fn list_all(&self) -> Result<Vec<Course>, AppError>;

    /// The courses that were changed last.
    async fn list_recent(&self, limit: u32) -> Result<Vec<Course>, AppError>;

    /// A course in any status.
    async fn find(&self, id: &CourseId) -> Result<Option<CourseOutline>, AppError>;

    /// A course in any status, by its web address.
    async fn find_by_slug(&self, slug: &str) -> Result<Option<CourseOutline>, AppError>;
}

/// Reads lessons.
#[async_trait]
pub trait LessonReader: Send + Sync {
    /// A lesson of a course in any status.
    async fn find(&self, id: &LessonId) -> Result<Option<Lesson>, AppError>;
}

/// Changes courses. `false` and `None` mean that the thing to change does not exist. Deleting returns
/// the files that were in it.
#[async_trait]
pub trait CourseWriter: Send + Sync {
    /// Adds a course. Fails with `COURSE_SLUG_TAKEN` when another one has the slug.
    async fn create(&self, course: &NewCourse) -> Result<(), AppError>;

    /// Replaces what is written about a course. Fails like `create`.
    async fn update(&self, id: &CourseId, draft: &CourseDraft) -> Result<bool, AppError>;

    /// Removes a course with its chapters and lessons. Fails with `COURSE_HAS_ENROLLMENTS` when
    /// somebody has it or is about to pay for it.
    async fn delete(&self, id: &CourseId) -> Result<Option<Vec<String>>, AppError>;

    /// Adds a chapter after the others and returns its position.
    async fn add_chapter(
        &self,
        course: &CourseId,
        id: &ChapterId,
        title: &LocalizedText,
    ) -> Result<Option<i32>, AppError>;

    /// Removes a chapter with its lessons.
    async fn delete_chapter(&self, id: &ChapterId) -> Result<Option<Vec<String>>, AppError>;

    /// Moves chapters, all or none, after `validate_order` against the locked rows.
    async fn reorder_chapters(
        &self,
        course: &CourseId,
        items: &[OrderItem],
    ) -> Result<bool, AppError>;

    /// Adds a lesson after the others and returns its position.
    async fn add_lesson(
        &self,
        chapter: &ChapterId,
        id: &LessonId,
        title: &LocalizedText,
    ) -> Result<Option<i32>, AppError>;

    /// Changes a lesson.
    async fn update_lesson(&self, id: &LessonId, changes: &LessonChanges)
    -> Result<bool, AppError>;

    /// Removes a lesson.
    async fn delete_lesson(&self, id: &LessonId) -> Result<Option<Vec<String>>, AppError>;

    /// Moves lessons like `reorder_chapters`.
    async fn reorder_lessons(
        &self,
        chapter: &ChapterId,
        items: &[OrderItem],
    ) -> Result<bool, AppError>;
}
