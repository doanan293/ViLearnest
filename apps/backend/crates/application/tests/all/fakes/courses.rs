//! Courses in memory.

use std::{
    collections::HashSet,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

use async_trait::async_trait;
use backend_domain::{
    courses::{
        course::{
            Chapter, Course, CourseDraft, CourseOutline, CourseStatus, Lesson, LessonChanges,
            LessonTitle, NewCourse,
        },
        errors::slug_taken,
        ordering::{OrderItem, validate_order},
        ports::{CourseReader, CourseWriter, LessonReader},
    },
    error::AppError,
    ids::{ChapterId, CourseId, LessonId, UserId},
    learning::ports::{EnrollmentReader, ProgressRepository},
    locale::LocalizedText,
};

/// Every port around courses. Counts how often it was asked anything.
#[derive(Default)]
pub(crate) struct FakeCourses {
    pub(crate) calls: AtomicU32,
    outlines: Mutex<Vec<CourseOutline>>,
    lessons: Mutex<Vec<Lesson>>,
    pub(crate) enrolled: Mutex<HashSet<(UserId, CourseId)>>,
    completed: Mutex<HashSet<(UserId, LessonId)>>,
}

impl FakeCourses {
    fn outlines(&self) -> std::sync::MutexGuard<'_, Vec<CourseOutline>> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        self.outlines.lock().unwrap()
    }

    fn find_where(&self, matches: impl Fn(&Course) -> bool) -> Option<CourseOutline> {
        let outlines = self.outlines();
        outlines
            .iter()
            .find(|outline| matches(&outline.course))
            .cloned()
    }

    fn list_where(&self, matches: impl Fn(&Course) -> bool) -> Vec<Course> {
        let outlines = self.outlines();
        let courses = outlines.iter().map(|outline| outline.course.clone());
        courses.filter(matches).collect()
    }
}

#[async_trait]
impl CourseReader for FakeCourses {
    async fn list_published(&self) -> Result<Vec<Course>, AppError> {
        Ok(self.list_where(|course| course.details.status == CourseStatus::Published))
    }

    async fn list_all(&self) -> Result<Vec<Course>, AppError> {
        Ok(self.list_where(|_| true))
    }

    async fn list_recent(&self, limit: u32) -> Result<Vec<Course>, AppError> {
        let mut courses = self.list_where(|_| true);
        courses.truncate(limit.try_into().unwrap());
        Ok(courses)
    }

    async fn find(&self, id: &CourseId) -> Result<Option<CourseOutline>, AppError> {
        Ok(self.find_where(|course| course.id == *id))
    }

    async fn find_by_slug(&self, slug: &str) -> Result<Option<CourseOutline>, AppError> {
        Ok(self.find_where(|course| course.details.slug == slug))
    }
}

#[async_trait]
impl LessonReader for FakeCourses {
    async fn find(&self, id: &LessonId) -> Result<Option<Lesson>, AppError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        let lessons = self.lessons.lock().unwrap();
        Ok(lessons.iter().find(|lesson| lesson.id == *id).cloned())
    }
}

#[async_trait]
impl CourseWriter for FakeCourses {
    async fn create(&self, new: &NewCourse) -> Result<(), AppError> {
        let mut outlines = self.outlines();
        let slug = &new.draft.details.slug;
        if outlines
            .iter()
            .any(|other| other.course.details.slug == *slug)
        {
            return Err(slug_taken());
        }
        outlines.push(CourseOutline {
            course: Course {
                id: new.id.clone(),
                details: new.draft.details.clone(),
            },
            description: new.draft.description.clone(),
            chapters: Vec::new(),
        });
        Ok(())
    }

    async fn update(&self, id: &CourseId, draft: &CourseDraft) -> Result<bool, AppError> {
        let mut outlines = self.outlines();
        let found = outlines.iter_mut().find(|outline| outline.course.id == *id);
        Ok(found
            .map(|outline| {
                outline.course.details = draft.details.clone();
                outline.description = draft.description.clone();
            })
            .is_some())
    }

    async fn delete(&self, id: &CourseId) -> Result<Option<Vec<String>>, AppError> {
        let mut outlines = self.outlines();
        let place = outlines.iter().position(|outline| outline.course.id == *id);
        Ok(place.map(|place| vec![outlines.remove(place).course.details.file_key]))
    }

    async fn add_chapter(
        &self,
        course: &CourseId,
        id: &ChapterId,
        title: &LocalizedText,
    ) -> Result<Option<i32>, AppError> {
        let mut outlines = self.outlines();
        let found = outlines
            .iter_mut()
            .find(|outline| outline.course.id == *course);
        Ok(found.map(|outline| {
            let position = i32::try_from(outline.chapters.len()).unwrap() + 1;
            let chapter = Chapter {
                id: id.clone(),
                title: title.clone(),
                position,
                lessons: Vec::new(),
            };
            outline.chapters.push(chapter);
            position
        }))
    }

    async fn delete_chapter(&self, id: &ChapterId) -> Result<Option<Vec<String>>, AppError> {
        let mut outlines = self.outlines();
        let mut chapters = outlines.iter().flat_map(|outline| &outline.chapters);
        let is_known = chapters.any(|chapter| chapter.id == *id);
        for outline in outlines.iter_mut() {
            outline.chapters.retain(|chapter| chapter.id != *id);
        }
        Ok(is_known.then(Vec::new))
    }

    async fn reorder_chapters(
        &self,
        course: &CourseId,
        items: &[OrderItem],
    ) -> Result<bool, AppError> {
        let mut outlines = self.outlines();
        let Some(outline) = outlines
            .iter_mut()
            .find(|outline| outline.course.id == *course)
        else {
            return Ok(false);
        };
        let siblings = outline.chapters.iter().map(|chapter| OrderItem {
            id: chapter.id.to_string(),
            position: chapter.position,
        });
        validate_order(items, &siblings.collect::<Vec<_>>())?;
        for chapter in &mut outline.chapters {
            if let Some(item) = items.iter().find(|item| item.id == chapter.id.as_str()) {
                chapter.position = item.position;
            }
        }
        outline.chapters.sort_by_key(|chapter| chapter.position);
        Ok(true)
    }

    async fn add_lesson(
        &self,
        chapter_id: &ChapterId,
        id: &LessonId,
        title: &LocalizedText,
    ) -> Result<Option<i32>, AppError> {
        let mut outlines = self.outlines();
        for outline in outlines.iter_mut() {
            let course = outline.course.clone();
            let mut chapters = outline.chapters.iter_mut();
            let Some(chapter) = chapters.find(|chapter| chapter.id == *chapter_id) else {
                continue;
            };
            let position = i32::try_from(chapter.lessons.len()).unwrap() + 1;
            let lesson = LessonTitle {
                id: id.clone(),
                title: title.clone(),
                position,
            };
            chapter.lessons.push(lesson);
            self.lessons.lock().unwrap().push(Lesson {
                id: id.clone(),
                title: title.clone(),
                description: LocalizedText::default(),
                thumbnail_key: None,
                video_key: None,
                position,
                chapter_id: chapter_id.clone(),
                chapter_title: chapter.title.clone(),
                course,
            });
            return Ok(Some(position));
        }
        Ok(None)
    }

    async fn update_lesson(
        &self,
        id: &LessonId,
        changes: &LessonChanges,
    ) -> Result<bool, AppError> {
        let mut lessons = self.lessons.lock().unwrap();
        let Some(lesson) = lessons.iter_mut().find(|lesson| lesson.id == *id) else {
            return Ok(false);
        };
        let write = |place: &mut Option<String>, change: &Option<String>| {
            if let Some(text) = change {
                *place = Some(text.clone()).filter(|text| !text.is_empty());
            }
        };
        write(&mut lesson.title.en, &changes.title.en);
        write(&mut lesson.title.vi, &changes.title.vi);
        write(&mut lesson.description.en, &changes.description.en);
        write(&mut lesson.description.vi, &changes.description.vi);
        write(&mut lesson.thumbnail_key, &changes.thumbnail_key);
        write(&mut lesson.video_key, &changes.video_key);
        Ok(true)
    }

    async fn delete_lesson(&self, id: &LessonId) -> Result<Option<Vec<String>>, AppError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        let mut lessons = self.lessons.lock().unwrap();
        let place = lessons.iter().position(|lesson| lesson.id == *id);
        Ok(place.map(|place| {
            let Lesson {
                thumbnail_key,
                video_key,
                ..
            } = lessons.remove(place);
            [thumbnail_key, video_key].into_iter().flatten().collect()
        }))
    }

    async fn reorder_lessons(
        &self,
        chapter: &ChapterId,
        items: &[OrderItem],
    ) -> Result<bool, AppError> {
        let outlines = self.outlines();
        let mut chapters = outlines.iter().flat_map(|outline| &outline.chapters);
        let Some(chapter) = chapters.find(|other| other.id == *chapter) else {
            return Ok(false);
        };
        let siblings = chapter.lessons.iter().map(|lesson| OrderItem {
            id: lesson.id.to_string(),
            position: lesson.position,
        });
        validate_order(items, &siblings.collect::<Vec<_>>())?;
        Ok(true)
    }
}

#[async_trait]
impl EnrollmentReader for FakeCourses {
    async fn is_active(&self, user: &UserId, course: &CourseId) -> Result<bool, AppError> {
        let enrolled = self.enrolled.lock().unwrap();
        Ok(enrolled.contains(&(user.clone(), course.clone())))
    }
}

#[async_trait]
impl ProgressRepository for FakeCourses {
    async fn completed(&self, user: &UserId) -> Result<HashSet<LessonId>, AppError> {
        let completed = self.completed.lock().unwrap();
        let own = completed.iter().filter(|(owner, _)| owner == user);
        Ok(own.map(|(_, lesson)| lesson.clone()).collect())
    }

    async fn complete(&self, user: &UserId, lesson: &LessonId) -> Result<(), AppError> {
        self.completed
            .lock()
            .unwrap()
            .insert((user.clone(), lesson.clone()));
        Ok(())
    }
}
