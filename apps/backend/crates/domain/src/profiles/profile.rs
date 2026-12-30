//! A user with their profile, and the rules for changing it.

use time::{Date, OffsetDateTime, format_description::well_known::Iso8601};
use url::Url;

use crate::{actor::Role, error::AppError, ids::UserId};

/// Longest name.
pub const MAX_NAME: usize = 100;
/// Longest key or address of a picture.
pub const MAX_IMAGE: usize = 500;
/// Longest date, spaces included.
pub const MAX_DATE: usize = 20;
/// Longest gender.
pub const MAX_GENDER: usize = 40;
/// Longest part of an address.
pub const MAX_PLACE: usize = 100;
/// Longest street and house.
pub const MAX_ADDRESS_LINE: usize = 240;
/// Longest text about oneself.
pub const MAX_BIO: usize = 500;
/// Longest link.
pub const MAX_URL: usize = 240;
/// Longest occupation.
pub const MAX_OCCUPATION: usize = 120;
/// Longest school or company.
pub const MAX_ORGANIZATION: usize = 160;
/// Fewest characters of a phone number, without the plus.
const MIN_PHONE: usize = 8;
/// Most characters of a phone number, without the plus.
pub const MAX_PHONE: usize = 29;

/// A user as they and admins see them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserProfile {
    /// The user's id.
    pub id: UserId,
    /// The name that others see.
    pub name: String,
    /// The address, as stored.
    pub email: String,
    /// A stored file, or a picture at Google or GitHub.
    pub image: Option<String>,
    /// What the user may do.
    pub role: Role,
    /// When they signed up.
    pub created_at: OffsetDateTime,
    /// Absent until it is saved for the first time.
    pub profile: Option<Profile>,
}

/// The part that is optional.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Profile {
    /// Birthday.
    pub date_of_birth: Option<Date>,
    /// Whether the phone number was confirmed.
    pub is_phone_verified: bool,
    /// Everything that is plain text.
    pub texts: ProfileTexts,
}

/// Texts of a profile.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProfileTexts {
    /// Free text.
    pub gender: Option<String>,
    /// With or without the country's number.
    pub phone_number: Option<String>,
    /// Country.
    pub country: Option<String>,
    /// Province or city.
    pub province: Option<String>,
    /// District.
    pub district: Option<String>,
    /// Ward.
    pub ward: Option<String>,
    /// Street and house.
    pub address_line: Option<String>,
    /// A few sentences.
    pub bio: Option<String>,
    /// Link to Facebook.
    pub facebook_url: Option<String>,
    /// Link to `LinkedIn`.
    pub linkedin_url: Option<String>,
    /// Link to GitHub.
    pub github_url: Option<String>,
    /// Link to a website.
    pub website_url: Option<String>,
    /// Job.
    pub occupation: Option<String>,
    /// School or company.
    pub organization: Option<String>,
    /// Degree.
    pub education: Option<String>,
}

/// What somebody typed.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProfileInput {
    /// Required.
    pub name: String,
    /// The picture.
    pub image: Option<String>,
    /// As `2000-12-31`.
    pub date_of_birth: Option<String>,
    /// Everything else.
    pub texts: ProfileTexts,
}

/// Checked values, ready to store. They replace the old ones.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProfileUpdate {
    /// The name.
    pub name: String,
    /// The picture.
    pub image: Option<String>,
    /// Everything else.
    pub profile: Profile,
}

impl ProfileInput {
    /// Trims and checks the input. A new phone number is not confirmed.
    ///
    /// # Errors
    ///
    /// `INVALID_PROFILE`, with the name of the field.
    pub fn check(
        self,
        current: Option<&Profile>,
        now: OffsetDateTime,
    ) -> Result<ProfileUpdate, AppError> {
        let texts = self.texts.check()?;
        let is_same_phone = current.is_some_and(|current| {
            current.is_phone_verified && current.texts.phone_number == texts.phone_number
        });
        Ok(ProfileUpdate {
            name: clean(Some(self.name), MAX_NAME, "name")?
                .ok_or_else(|| invalid("name", "is required"))?,
            image: clean(self.image, MAX_IMAGE, "image")?,
            profile: Profile {
                date_of_birth: clean_date(self.date_of_birth, now)?,
                is_phone_verified: is_same_phone && texts.phone_number.is_some(),
                texts,
            },
        })
    }
}

impl ProfileTexts {
    fn check(self) -> Result<Self, AppError> {
        Ok(Self {
            gender: clean(self.gender, MAX_GENDER, "gender")?,
            phone_number: clean_phone(self.phone_number)?,
            country: clean(self.country, MAX_PLACE, "country")?,
            province: clean(self.province, MAX_PLACE, "province")?,
            district: clean(self.district, MAX_PLACE, "district")?,
            ward: clean(self.ward, MAX_PLACE, "ward")?,
            address_line: clean(self.address_line, MAX_ADDRESS_LINE, "addressLine")?,
            bio: clean(self.bio, MAX_BIO, "bio")?,
            facebook_url: clean_url(self.facebook_url, "facebookUrl")?,
            linkedin_url: clean_url(self.linkedin_url, "linkedinUrl")?,
            github_url: clean_url(self.github_url, "githubUrl")?,
            website_url: clean_url(self.website_url, "websiteUrl")?,
            occupation: clean(self.occupation, MAX_OCCUPATION, "occupation")?,
            organization: clean(self.organization, MAX_ORGANIZATION, "organization")?,
            education: clean(self.education, MAX_ORGANIZATION, "education")?,
        })
    }
}

/// The user of a profile does not exist.
#[must_use]
pub fn user_not_found() -> AppError {
    AppError::not_found("USER_NOT_FOUND", "User not found")
}

fn invalid(field: &str, problem: &str) -> AppError {
    AppError::invalid_input("INVALID_PROFILE", format!("{field} {problem}"))
}

/// Trims, and turns an empty text into nothing.
fn clean(value: Option<String>, max: usize, field: &str) -> Result<Option<String>, AppError> {
    let value = value.map(|text| text.trim().to_owned());
    match value.filter(|text| !text.is_empty()) {
        Some(text) if text.chars().count() > max => Err(invalid(field, "is too long")),
        other => Ok(other),
    }
}

/// Adds `https://` when it is missing.
fn clean_url(value: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(text) = clean(value, MAX_URL, field)? else {
        return Ok(None);
    };
    let lower = text.to_ascii_lowercase();
    let full = if lower.starts_with("http://") || lower.starts_with("https://") {
        text
    } else {
        format!("https://{text}")
    };
    let url = Url::parse(&full).map_err(|_| invalid(field, "must be a valid URL"))?;
    Ok(Some(url.into()))
}

fn clean_date(value: Option<String>, now: OffsetDateTime) -> Result<Option<Date>, AppError> {
    let field = "dateOfBirth";
    let Some(text) = clean(value, MAX_DATE, field)? else {
        return Ok(None);
    };
    let date =
        Date::parse(&text, &Iso8601::DATE).map_err(|_| invalid(field, "must be a valid date"))?;
    if date > now.date() {
        return Err(invalid(field, "cannot be in the future"));
    }
    Ok(Some(date))
}

fn clean_phone(value: Option<String>) -> Result<Option<String>, AppError> {
    let field = "phoneNumber";
    let Some(text) = clean(value, MAX_PHONE + 1, field)? else {
        return Ok(None);
    };
    let number = text.strip_prefix('+').unwrap_or(&text);
    let is_allowed = |c: char| c.is_ascii_digit() || c.is_whitespace() || "().-".contains(c);
    let is_valid = (MIN_PHONE..=MAX_PHONE).contains(&number.chars().count())
        && number.starts_with(|c: char| c.is_ascii_digit())
        && number.chars().all(is_allowed);
    if is_valid {
        Ok(Some(text))
    } else {
        Err(invalid(field, "must be a valid phone number"))
    }
}

#[cfg(test)]
mod tests {
    use time::Duration;

    use super::*;

    fn now() -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH + Duration::days(20_000)
    }

    fn check(change: impl FnOnce(&mut ProfileInput)) -> Result<ProfileUpdate, AppError> {
        let mut input = ProfileInput {
            name: "An".to_owned(),
            ..ProfileInput::default()
        };
        change(&mut input);
        input.check(None, now())
    }

    #[test]
    fn texts_are_trimmed_and_links_completed() {
        let update = check(|input| {
            input.name = "  An Nguyễn ".to_owned();
            input.date_of_birth = Some("2000-02-29".to_owned());
            input.texts.phone_number = Some(" +84 901 234 567 ".to_owned());
            input.texts.facebook_url = Some("facebook.com/an".to_owned());
            input.texts.website_url = Some("HTTP://an.example".to_owned());
            input.texts.bio = Some("  ".to_owned());
        })
        .unwrap();
        let texts = update.profile.texts;
        assert_eq!(update.name, "An Nguyễn");
        assert_eq!(
            update.profile.date_of_birth.unwrap().to_string(),
            "2000-02-29"
        );
        assert_eq!(texts.phone_number, Some("+84 901 234 567".to_owned()));
        assert_eq!(
            texts.facebook_url,
            Some("https://facebook.com/an".to_owned())
        );
        assert_eq!(texts.website_url, Some("http://an.example/".to_owned()));
        assert_eq!(texts.bio, None);
    }

    #[test]
    fn wrong_values_are_refused_by_name() {
        type Break = fn(&mut ProfileInput);
        let breaks: [(Break, &str); 11] = [
            (|input| input.name = " ".to_owned(), "name is required"),
            (|input| input.name = "ă".repeat(101), "name is too long"),
            (
                |input| input.date_of_birth = Some("2000-02-30".to_owned()),
                "dateOfBirth must",
            ),
            (
                |input| input.date_of_birth = Some("2999-01-01".to_owned()),
                "dateOfBirth cannot",
            ),
            (
                |input| input.texts.phone_number = Some("abc".to_owned()),
                "phoneNumber must",
            ),
            (
                |input| input.texts.phone_number = Some("+(84) 901 234".to_owned()),
                "phoneNumber must",
            ),
            (
                |input| input.texts.phone_number = Some("1234567".to_owned()),
                "phoneNumber must",
            ),
            (
                |input| input.texts.github_url = Some("javascript:alert(1)".to_owned()),
                "githubUrl must",
            ),
            (
                |input| input.texts.website_url = Some("https://".to_owned()),
                "websiteUrl must",
            ),
            (
                |input| input.texts.bio = Some("a".repeat(501)),
                "bio is too long",
            ),
            (
                |input| input.image = Some("a".repeat(501)),
                "image is too long",
            ),
        ];
        for (break_it, detail) in breaks {
            let error = check(break_it).unwrap_err();
            assert_eq!(error.code, "INVALID_PROFILE");
            assert!(error.detail.starts_with(detail), "{}", error.detail);
        }
        assert!(check(|input| input.name = "ă".repeat(100)).is_ok());
    }

    #[test]
    fn a_confirmed_phone_stays_confirmed_until_it_changes() {
        let texts = |phone: Option<&str>| ProfileTexts {
            phone_number: phone.map(str::to_owned),
            ..ProfileTexts::default()
        };
        let current = Profile {
            is_phone_verified: true,
            texts: texts(Some("+84901234567")),
            ..Profile::default()
        };
        for (phone, expected) in [
            (Some("+84901234567"), true),
            (Some("+84999888777"), false),
            (None, false),
        ] {
            let input = ProfileInput {
                name: "An".to_owned(),
                texts: texts(phone),
                ..ProfileInput::default()
            };
            let update = input.check(Some(&current), now()).unwrap();
            assert_eq!(update.profile.is_phone_verified, expected, "{phone:?}");
        }
    }
}
