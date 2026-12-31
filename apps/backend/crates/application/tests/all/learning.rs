//! Learning in a course.

use backend_application::learning::{
    complete_lesson::CompleteLesson, get_learner_course::GetLearnerCourse, get_lesson::GetLesson,
};
use backend_domain::{
    actor::{Actor, Role},
    courses::course::{CourseStatus, LessonTitle},
    error::AppError,
    ids::LessonId,
};

use crate::courses::{Studio, actor};

struct Classroom {
    studio: Studio,
    lesson: LessonTitle,
}

impl Classroom {
    /// One archived course that `learner` has.
    async fn new() -> Self {
        let studio = Studio::new();
        let id = studio
            .course("rust", CourseStatus::Archived)
            .await
            .course
            .id;
        let lesson = studio.lesson(&id).await;
        let learner = actor("learner", Role::User).user_id;
        studio.store.enrolled.lock().unwrap().insert((learner, id));
        Self { studio, lesson }
    }

    async fn complete(&self, actor: &Actor, lesson: &LessonId) -> Result<(), AppError> {
        let store = &self.studio.store;
        CompleteLesson::new(store.clone(), store.clone(), store.clone())
            .execute(actor, lesson)
            .await
    }

    async fn is_completed(&self, actor: &Actor) -> Result<bool, AppError> {
        let store = &self.studio.store;
        let get = GetLesson::new(store.clone(), store.clone(), store.clone());
        let page = get.execute(actor, &self.lesson.id).await?;
        Ok(page.is_completed)
    }

    async fn open(&self, actor: &Actor, slug: &str) -> Result<usize, AppError> {
        let store = &self.studio.store;
        let get = GetLearnerCourse::new(store.clone(), store.clone(), store.clone());
        Ok(get.execute(actor, slug).await?.completed.len())
    }
}

#[tokio::test]
async fn a_learner_finishes_a_lesson_of_an_archived_course() {
    let room = Classroom::new().await;
    let learner = actor("learner", Role::User);
    assert!(!room.is_completed(&learner).await.unwrap());
    for _ in 0..2 {
        room.complete(&learner, &room.lesson.id).await.unwrap();
    }
    assert!(room.is_completed(&learner).await.unwrap());
    assert_eq!(room.open(&learner, "rust").await.unwrap(), 1);
}

#[tokio::test]
async fn nobody_else_gets_in() {
    let room = Classroom::new().await;
    let stranger = actor("other", Role::User);
    let results = [
        room.complete(&stranger, &room.lesson.id).await.unwrap_err(),
        room.is_completed(&stranger).await.unwrap_err(),
        room.open(&stranger, "rust").await.unwrap_err(),
    ];
    assert!(results.iter().all(|error| error.code == "NOT_ENROLLED"));
}

#[tokio::test]
async fn an_admin_opens_every_course_without_having_it() {
    let room = Classroom::new().await;
    let admin = actor("admin", Role::Admin);
    assert_eq!(room.open(&admin, "rust").await.unwrap(), 0);
    room.complete(&admin, &room.lesson.id).await.unwrap();
    assert!(room.is_completed(&admin).await.unwrap());
}

#[tokio::test]
async fn missing_things_are_not_found() {
    let room = Classroom::new().await;
    let learner = actor("learner", Role::User);
    let missing = room.complete(&learner, &LessonId::new("nothing")).await;
    assert_eq!(missing.unwrap_err().code, "LESSON_NOT_FOUND");
    let missing = room.open(&learner, "nothing").await;
    assert_eq!(missing.unwrap_err().code, "COURSE_NOT_FOUND");
}
