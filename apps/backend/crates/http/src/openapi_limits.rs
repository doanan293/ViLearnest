//! The lengths that requests may have, so that forms can check them before they ask the API.

use backend_domain::{accounts::password, accounts::user::MAX_NAME_LENGTH, profiles::profile};
use utoipa::openapi::{Components, RefOr, Schema};

/// A type of request, one of its fields, and the fewest and most characters of that field.
type Limit = (&'static str, &'static str, Option<usize>, usize);

/// The phone number may start with a plus, which its own limits do not count.
const PHONE_WITH_PLUS: usize = profile::MAX_PHONE + 1;

const LIMITS: &[Limit] = &[
    ("SignUpBody", "name", Some(1), MAX_NAME_LENGTH),
    ("SignUpBody", "password", PASSWORD_MIN, password::MAX_LENGTH),
    (
        "ResetPasswordBody",
        "password",
        PASSWORD_MIN,
        password::MAX_LENGTH,
    ),
    ("ProfileBody", "name", Some(1), profile::MAX_NAME),
    ("ProfileBody", "image", None, profile::MAX_IMAGE),
    ("ProfileBody", "dateOfBirth", None, profile::MAX_DATE),
    ("ProfileBody", "gender", None, profile::MAX_GENDER),
    ("ProfileBody", "phoneNumber", None, PHONE_WITH_PLUS),
    ("ProfileBody", "country", None, profile::MAX_PLACE),
    ("ProfileBody", "province", None, profile::MAX_PLACE),
    ("ProfileBody", "district", None, profile::MAX_PLACE),
    ("ProfileBody", "ward", None, profile::MAX_PLACE),
    (
        "ProfileBody",
        "addressLine",
        None,
        profile::MAX_ADDRESS_LINE,
    ),
    ("ProfileBody", "bio", None, profile::MAX_BIO),
    ("ProfileBody", "facebookUrl", None, profile::MAX_URL),
    ("ProfileBody", "linkedinUrl", None, profile::MAX_URL),
    ("ProfileBody", "githubUrl", None, profile::MAX_URL),
    ("ProfileBody", "websiteUrl", None, profile::MAX_URL),
    ("ProfileBody", "occupation", None, profile::MAX_OCCUPATION),
    (
        "ProfileBody",
        "organization",
        None,
        profile::MAX_ORGANIZATION,
    ),
    ("ProfileBody", "education", None, profile::MAX_ORGANIZATION),
];
const PASSWORD_MIN: Option<usize> = Some(password::MIN_LENGTH);

/// Writes the limits into the types that requests have.
pub(crate) fn describe(components: &mut Components) {
    for (name, field, min, max) in LIMITS {
        let schema = components.schemas.get_mut(*name);
        if let Some(RefOr::T(Schema::Object(body))) = schema
            && let Some(RefOr::T(Schema::Object(text))) = body.properties.get_mut(*field)
        {
            text.min_length = *min;
            text.max_length = Some(*max);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_limit_belongs_to_a_field_that_exists() {
        let document = serde_json::to_value(crate::openapi::document()).unwrap();
        for (name, field, min, max) in LIMITS {
            let text = &document["components"]["schemas"][name]["properties"][field];
            assert_eq!(text["maxLength"], *max, "{name}.{field}");
            assert_eq!(text["minLength"].as_u64(), min.map(|min| min as u64));
        }
    }
}
