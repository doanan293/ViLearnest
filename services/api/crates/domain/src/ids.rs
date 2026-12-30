//! Typed identifiers, so a course id is never passed where a lesson id belongs.

use std::fmt;

macro_rules! id_type {
    ($name:ident, $what:literal) => {
        #[doc = concat!("Id of ", $what, ".")]
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(String);

        impl $name {
            /// Wraps an id from a request, a row or a generator.
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            /// The plain text of the id.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

id_type!(UserId, "a user");
id_type!(CourseId, "a course");
id_type!(ChapterId, "a chapter");
id_type!(LessonId, "a lesson");
id_type!(EnrollmentId, "an enrollment");
