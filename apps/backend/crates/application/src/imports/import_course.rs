//! Imports a prepared course.

use std::sync::Arc;

use backend_domain::{
    error::AppError,
    imports::ports::{CourseImporter, CourseSource, MediaStore},
    profiles::profile::user_not_found,
};

/// Uploads the files of a course and writes it.
pub struct ImportCourse {
    source: Arc<dyn CourseSource>,
    importer: Arc<dyn CourseImporter>,
    media: Arc<dyn MediaStore>,
}

impl ImportCourse {
    /// Needs the prepared courses, the stored ones and the file storage.
    pub fn new(
        source: Arc<dyn CourseSource>,
        importer: Arc<dyn CourseImporter>,
        media: Arc<dyn MediaStore>,
    ) -> Self {
        Self {
            source,
            importer,
            media,
        }
    }

    /// Imports the course `name` for the user with the address `author`. It takes the place of an
    /// older one with the same slug, unless somebody has that one.
    ///
    /// # Errors
    ///
    /// `USER_NOT_FOUND`, `COURSE_HAS_ENROLLMENTS`, or what is wrong with the prepared course.
    pub async fn execute(&self, name: &str, author: &str) -> Result<(), AppError> {
        let author = self.importer.find_author(author).await?;
        let author = author.ok_or_else(user_not_found)?;
        let plan = self.source.read(name)?.plan()?;
        // Asked before the long upload; `replace` asks again.
        self.importer
            .check_replaceable(&plan.draft.details.slug)
            .await?;
        for file in &plan.files {
            self.media.upload(file).await?;
        }
        self.importer.replace(&author, &plan).await
    }
}
