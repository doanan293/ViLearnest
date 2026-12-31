//! Edits a lesson.

use std::sync::Arc;

use backend_domain::{
    actor::Actor,
    courses::{
        course::{Lesson, LessonChanges},
        errors::lesson_not_found,
        ports::{CourseWriter, LessonReader},
    },
    error::AppError,
    ids::LessonId,
};

use crate::courses::CourseFiles;

/// Changes lessons.
pub struct UpdateLesson {
    lessons: Arc<dyn LessonReader>,
    writer: Arc<dyn CourseWriter>,
    files: CourseFiles,
}

impl UpdateLesson {
    /// Needs the stored lessons, the way to change them, and their files.
    pub fn new(
        lessons: Arc<dyn LessonReader>,
        writer: Arc<dyn CourseWriter>,
        files: CourseFiles,
    ) -> Self {
        Self {
            lessons,
            writer,
            files,
        }
    }

    /// Changes what `changes` names and keeps the rest.
    ///
    /// # Errors
    ///
    /// `ADMIN_REQUIRED`, `TITLE_REQUIRED`, `INVALID_COURSE`, `LESSON_NOT_FOUND`, or `FILE_MISSING`
    /// for a picture or video that is gone.
    pub async fn execute(
        &self,
        actor: &Actor,
        id: &LessonId,
        changes: &LessonChanges,
    ) -> Result<Lesson, AppError> {
        actor.require_admin()?;
        let lesson = self.lessons.find(id).await?.ok_or_else(lesson_not_found)?;
        changes.check(&lesson)?;
        let mut replaced = Vec::new();
        for (old, new) in [
            (&lesson.thumbnail_key, &changes.thumbnail_key),
            (&lesson.video_key, &changes.video_key),
        ] {
            self.files
                .check_replacement(old.as_ref(), new.as_ref())
                .await?;
            replaced.extend(old.clone().filter(|_| new.is_some() && new != old));
        }
        self.writer.update_lesson(id, changes).await?;
        self.files.clean(replaced).await;
        self.lessons.find(id).await?.ok_or_else(lesson_not_found)
    }
}
