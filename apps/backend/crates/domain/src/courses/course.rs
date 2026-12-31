//! What a course is made of.

use crate::{
    error::AppError,
    ids::{ChapterId, CourseId, LessonId, UserId},
    locale::{Locale, LocalizedText},
};

macro_rules! stored_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$variant_doc:meta])* $variant:ident),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum $name {
            $($(#[$variant_doc])* $variant),+
        }

        impl $name {
            /// The name in the database.
            #[must_use]
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($variant)),+
                }
            }

            /// Reads a name from the database.
            #[must_use]
            pub fn parse(name: &str) -> Option<Self> {
                match name {
                    $(stringify!($variant) => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

stored_enum! {
    /// How much a learner should already know.
    CourseLevel {
        /// Nothing.
        Beginner,
        /// The basics.
        Intermediate,
        /// A lot.
        Advanced,
    }
}

stored_enum! {
    /// Who can see a course.
    CourseStatus {
        /// Only admins.
        Draft,
        /// Everybody.
        Published,
        /// Only admins, and learners who already have it.
        Archived,
    }
}

/// What lists show about a course.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CourseDetails {
    /// The title, in at least one language.
    pub title: LocalizedText,
    /// One or two sentences.
    pub small_description: LocalizedText,
    /// The stored picture.
    pub file_key: String,
    /// Whole dollars.
    pub price: i32,
    /// Hours.
    pub duration: i32,
    /// How hard it is.
    pub level: CourseLevel,
    /// The topic.
    pub category: String,
    /// The course's part of its web address.
    pub slug: String,
    /// Who can see it.
    pub status: CourseStatus,
}

/// A course as lists show it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Course {
    /// Its id.
    pub id: CourseId,
    /// Everything else.
    pub details: CourseDetails,
}

/// A course with everything except the contents of its lessons.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CourseOutline {
    /// What lists show.
    pub course: Course,
    /// The long description, a rich-text document.
    pub description: LocalizedText,
    /// In order.
    pub chapters: Vec<Chapter>,
}

/// A part of a course.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chapter {
    /// Its id.
    pub id: ChapterId,
    /// The title, in at least one language.
    pub title: LocalizedText,
    /// Its place in the course, from 1.
    pub position: i32,
    /// In order.
    pub lessons: Vec<LessonTitle>,
}

/// What visitors may know about a lesson.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LessonTitle {
    /// Its id.
    pub id: LessonId,
    /// The title, in at least one language.
    pub title: LocalizedText,
    /// Its place in the chapter, from 1.
    pub position: i32,
}

/// A lesson with its contents, for admins and learners who have the course.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lesson {
    /// Its id.
    pub id: LessonId,
    /// The title, in at least one language.
    pub title: LocalizedText,
    /// The text, a rich-text document.
    pub description: LocalizedText,
    /// The stored picture of the video.
    pub thumbnail_key: Option<String>,
    /// The stored video.
    pub video_key: Option<String>,
    /// Its place in the chapter, from 1.
    pub position: i32,
    /// The chapter it is in.
    pub chapter_id: ChapterId,
    /// The title of that chapter.
    pub chapter_title: LocalizedText,
    /// The course it is in.
    pub course: Course,
}

/// Whole dollars. Stripe charges at most 999,999.99.
const MAX_PRICE: i32 = 999_999;

/// What an admin writes about a course.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CourseDraft {
    /// What lists show.
    pub details: CourseDetails,
    /// The long description.
    pub description: LocalizedText,
}

impl CourseDraft {
    /// Checks what an admin typed.
    ///
    /// # Errors
    ///
    /// `TITLE_REQUIRED` or `INVALID_COURSE`.
    pub fn check(&self) -> Result<(), AppError> {
        let details = &self.details;
        require_title(&details.title)?;
        for (name, value) in [
            ("fileKey", &details.file_key),
            ("category", &details.category),
            ("slug", &details.slug),
        ] {
            if value.trim().is_empty() {
                return Err(invalid_course(&format!("{name} is required")));
            }
        }
        if details.price < 0 || details.duration < 0 {
            return Err(invalid_course("price and duration cannot be negative"));
        }
        if details.price > MAX_PRICE {
            return Err(invalid_course("price is more than Stripe can charge"));
        }
        Ok(())
    }
}

/// A course that does not exist yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewCourse {
    /// Its id.
    pub id: CourseId,
    /// The admin who creates it.
    pub author: UserId,
    /// Everything else.
    pub draft: CourseDraft,
}

impl NewCourse {
    /// Fills the required column for a price at Stripe. A name that does not start with `price_`
    /// means that the checkout uses the price of the course.
    #[must_use]
    pub fn placeholder_price_id(&self) -> String {
        format!("mock-price-id-{}", self.id)
    }
}

/// Changes to a lesson. A missing text stays as it is, so saving one language keeps the other. An
/// empty text removes what was there.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LessonChanges {
    /// The title.
    pub title: LocalizedText,
    /// The text.
    pub description: LocalizedText,
    /// The stored picture of the video.
    pub thumbnail_key: Option<String>,
    /// The stored video.
    pub video_key: Option<String>,
}

impl LessonChanges {
    /// Checks that the lesson still has a title afterwards.
    ///
    /// # Errors
    ///
    /// `TITLE_REQUIRED`.
    pub fn check(&self, lesson: &Lesson) -> Result<(), AppError> {
        require_title(&LocalizedText {
            en: self.title.en.clone().or_else(|| lesson.title.en.clone()),
            vi: self.title.vi.clone().or_else(|| lesson.title.vi.clone()),
        })
    }
}

/// Courses, chapters and lessons need a title in at least one language.
///
/// # Errors
///
/// `TITLE_REQUIRED`.
pub fn require_title(title: &LocalizedText) -> Result<(), AppError> {
    match title.pick(Locale::En) {
        Some(_) => Ok(()),
        None => Err(AppError::invalid_input(
            "TITLE_REQUIRED",
            "A title is required in English or Vietnamese",
        )),
    }
}

fn invalid_course(detail: &str) -> AppError {
    AppError::invalid_input("INVALID_COURSE", detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> CourseDraft {
        CourseDraft {
            details: CourseDetails {
                title: LocalizedText {
                    en: None,
                    vi: Some("Khóa học".to_owned()),
                },
                small_description: LocalizedText::default(),
                file_key: "courses/a.png".to_owned(),
                price: 0,
                duration: 0,
                level: CourseLevel::Beginner,
                category: "Design".to_owned(),
                slug: "khoa-hoc".to_owned(),
                status: CourseStatus::Draft,
            },
            description: LocalizedText::default(),
        }
    }

    #[test]
    fn one_language_and_a_price_of_zero_are_enough() {
        assert!(draft().check().is_ok());
    }

    #[test]
    fn a_course_needs_a_title_and_sensible_values() {
        type Break = fn(&mut CourseDetails);
        let breaks: [(Break, &str); 7] = [
            (|d| d.title.vi = Some(" ".to_owned()), "TITLE_REQUIRED"),
            (|d| d.file_key.clear(), "INVALID_COURSE"),
            (|d| d.category = " ".to_owned(), "INVALID_COURSE"),
            (|d| d.slug.clear(), "INVALID_COURSE"),
            (|d| d.price = -1, "INVALID_COURSE"),
            (|d| d.price = 1_000_000, "INVALID_COURSE"),
            (|d| d.duration = -1, "INVALID_COURSE"),
        ];
        for (break_it, code) in breaks {
            let mut draft = draft();
            break_it(&mut draft.details);
            assert_eq!(draft.check().unwrap_err().code, code, "{draft:?}");
        }
    }

    #[test]
    fn stored_names_are_read_back() {
        assert_eq!(CourseLevel::parse("Advanced"), Some(CourseLevel::Advanced));
        assert_eq!(CourseStatus::Archived.as_str(), "Archived");
        assert_eq!(CourseStatus::parse("archived"), None);
    }
}
