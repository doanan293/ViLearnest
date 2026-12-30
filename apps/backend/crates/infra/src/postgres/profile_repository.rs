//! Users with their profiles.

use async_trait::async_trait;
use backend_domain::{
    actor::Role,
    error::AppError,
    ids::UserId,
    profiles::{
        ports::ProfileRepository,
        profile::{Profile, ProfileTexts, ProfileUpdate, UserProfile},
    },
};
use sqlx::PgPool;
use time::PrimitiveDateTime;

use super::rows::database_error;

/// Works on the tables `user` and `user_profile`.
#[derive(Clone, Debug)]
pub struct PgProfileRepository {
    pool: PgPool,
}

impl PgProfileRepository {
    /// Works on `pool`.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// A user, and the columns of the profile, which are all empty when there is none.
struct ProfileRow {
    id: String,
    name: String,
    email: String,
    image: Option<String>,
    role: Option<String>,
    created_at: PrimitiveDateTime,
    phone_verified: Option<bool>,
    date_of_birth: Option<PrimitiveDateTime>,
    gender: Option<String>,
    phone_number: Option<String>,
    country: Option<String>,
    province: Option<String>,
    district: Option<String>,
    ward: Option<String>,
    address_line: Option<String>,
    bio: Option<String>,
    facebook_url: Option<String>,
    linkedin_url: Option<String>,
    github_url: Option<String>,
    website_url: Option<String>,
    occupation: Option<String>,
    organization: Option<String>,
    education: Option<String>,
}

impl From<ProfileRow> for UserProfile {
    fn from(row: ProfileRow) -> Self {
        let texts = ProfileTexts {
            gender: row.gender,
            phone_number: row.phone_number,
            country: row.country,
            province: row.province,
            district: row.district,
            ward: row.ward,
            address_line: row.address_line,
            bio: row.bio,
            facebook_url: row.facebook_url,
            linkedin_url: row.linkedin_url,
            github_url: row.github_url,
            website_url: row.website_url,
            occupation: row.occupation,
            organization: row.organization,
            education: row.education,
        };
        let date_of_birth = row.date_of_birth.map(PrimitiveDateTime::date);
        Self {
            id: UserId::new(row.id),
            name: row.name,
            email: row.email,
            image: row.image,
            role: Role::parse(row.role.as_deref()),
            created_at: row.created_at.assume_utc(),
            profile: row.phone_verified.map(|is_phone_verified| Profile {
                date_of_birth,
                is_phone_verified,
                texts,
            }),
        }
    }
}

/// The columns of a `ProfileRow`, then the given end of the query.
macro_rules! select_profiles {
    ($end:literal $(, $parameter:expr)*) => {
        sqlx::query_as!(
            ProfileRow,
            r#"SELECT u.id, u.name, u.email, u.image, u.role, u."createdAt" AS created_at,
                      p."phoneVerified" AS "phone_verified?", p."dateOfBirth" AS date_of_birth,
                      p.gender, p."phoneNumber" AS phone_number, p.country, p.province, p.district,
                      p.ward, p."addressLine" AS address_line, p.bio,
                      p."facebookUrl" AS facebook_url, p."linkedinUrl" AS linkedin_url,
                      p."githubUrl" AS github_url, p."websiteUrl" AS website_url, p.occupation,
                      p.organization, p.education
               FROM "user" u LEFT JOIN user_profile p ON p."userId" = u.id "# + $end
            $(, $parameter)*
        )
    };
}

#[async_trait]
impl ProfileRepository for PgProfileRepository {
    async fn list(&self) -> Result<Vec<UserProfile>, AppError> {
        let rows = select_profiles!(r#"ORDER BY u."createdAt" DESC, u.id"#)
            .fetch_all(&self.pool)
            .await
            .map_err(database_error)?;
        Ok(rows.into_iter().map(UserProfile::from).collect())
    }

    async fn find(&self, id: &UserId) -> Result<Option<UserProfile>, AppError> {
        let row = select_profiles!("WHERE u.id = $1", id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(database_error)?;
        Ok(row.map(UserProfile::from))
    }

    async fn update(&self, id: &UserId, update: &ProfileUpdate) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let user = sqlx::query!(
            r#"UPDATE "user" SET name = $2, image = $3 WHERE id = $1"#,
            id.as_str(),
            update.name,
            update.image
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        if user.rows_affected() == 0 {
            return Ok(false);
        }
        let Profile {
            date_of_birth,
            is_phone_verified,
            texts,
        } = &update.profile;
        sqlx::query!(
            r#"INSERT INTO user_profile ("userId", "phoneVerified", "dateOfBirth", gender,
                   "phoneNumber", country, province, district, ward, "addressLine", bio,
                   "facebookUrl", "linkedinUrl", "githubUrl", "websiteUrl", occupation,
                   organization, education)
               VALUES ($1, $2, $3::date, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16,
                   $17, $18)
               ON CONFLICT ("userId") DO UPDATE SET
                   "phoneVerified" = excluded."phoneVerified",
                   "dateOfBirth" = excluded."dateOfBirth", gender = excluded.gender,
                   "phoneNumber" = excluded."phoneNumber", country = excluded.country,
                   province = excluded.province, district = excluded.district,
                   ward = excluded.ward, "addressLine" = excluded."addressLine",
                   bio = excluded.bio, "facebookUrl" = excluded."facebookUrl",
                   "linkedinUrl" = excluded."linkedinUrl", "githubUrl" = excluded."githubUrl",
                   "websiteUrl" = excluded."websiteUrl", occupation = excluded.occupation,
                   organization = excluded.organization, education = excluded.education"#,
            id.as_str(),
            is_phone_verified,
            *date_of_birth as Option<time::Date>,
            texts.gender,
            texts.phone_number,
            texts.country,
            texts.province,
            texts.district,
            texts.ward,
            texts.address_line,
            texts.bio,
            texts.facebook_url,
            texts.linkedin_url,
            texts.github_url,
            texts.website_url,
            texts.occupation,
            texts.organization,
            texts.education
        )
        .execute(&mut *transaction)
        .await
        .map_err(database_error)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(true)
    }
}
