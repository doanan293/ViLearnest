//! Builds everything the server needs. The only file that knows the `infra` crate.

use std::{
    error::Error,
    path::{Path, PathBuf},
    sync::Arc,
};

use backend_application::{
    accounts::{
        CodeChecker, PasswordChecker, SessionStarter, SocialProviders,
        check_email_exists::CheckEmailExists, finish_social_sign_in::FinishSocialSignIn,
        get_session::GetSession, reset_password::ResetPassword, send_code::SendCode,
        sign_in_with_code::SignInWithCode, sign_in_with_password::SignInWithPassword,
        sign_out::SignOut, sign_up::SignUp, start_social_sign_in::StartSocialSignIn,
        verify_email::VerifyEmail,
    },
    courses::{
        CourseFiles, create_chapter::CreateChapter, create_course::CreateCourse,
        create_lesson::CreateLesson, delete_chapter::DeleteChapter, delete_course::DeleteCourse,
        delete_lesson::DeleteLesson, get_admin_course::GetAdminCourse,
        get_admin_lesson::GetAdminLesson, get_course::GetCourse,
        list_admin_courses::ListAdminCourses, list_courses::ListCourses,
        list_recent_courses::ListRecentCourses, reorder_chapters::ReorderChapters,
        reorder_lessons::ReorderLessons, update_course::UpdateCourse, update_lesson::UpdateLesson,
    },
    dashboard::{get_dashboard_stats::GetDashboardStats, get_enrollment_stats::GetEnrollmentStats},
    enrollments::{
        CheckoutActivator, check_enrollment::CheckEnrollment, confirm_checkout::ConfirmCheckout,
        handle_payment_event::HandlePaymentEvent, list_enrolled_courses::ListEnrolledCourses,
        start_enrollment::StartEnrollment,
    },
    imports::{
        apply_translations::{ApplyTranslations, TranslationOptions, TranslationReport},
        import_course::ImportCourse,
    },
    learning::{
        complete_lesson::CompleteLesson, get_learner_course::GetLearnerCourse,
        get_lesson::GetLesson,
    },
    profiles::{get_profile::GetProfile, list_users::ListUsers, update_profile::UpdateProfile},
    storage::{create_upload_url::CreateUploadUrl, delete_file::DeleteFile},
};
use backend_domain::{
    accounts::{
        origin::TrustedOrigins,
        ports::{EmailSender, SocialProvider},
    },
    enrollments::ports::PaymentGateway,
    error::AppError,
    ports::Clock,
    storage::ports::FileStorage,
};
use backend_infra::{
    cleaner::UnusedFileCleaner,
    email::{
        log_sender::LogSender,
        smtp_sender::{SmtpSender, resend},
    },
    http_client,
    imports::{course_folder::CourseFolder, translation_file::read_translations},
    oauth::{OAuthApp, github::GitHub, google::Google},
    postgres::{
        PgPool, code_repository::PgCodeRepository, connect, course_importer::PgCourseImporter,
        course_reader::PgCourseReader, course_writer::PgCourseWriter,
        customer_repository::PgCustomerRepository, dashboard_reader::PgDashboardReader,
        enrollment_repository::PgEnrollmentRepository, learning_repository::PgLearningRepository,
        migrator, profile_repository::PgProfileRepository, session_repository::PgSessionRepository,
        storage_usage::PgStorageUsage, translation_store::PgTranslationStore,
        upload_log::PgUploadLog, user_repository::PgUserRepository,
    },
    s3::{Bucket, S3Storage},
    security::{random::RandomSecrets, scrypt_hasher::ScryptHasher},
    stripe::{
        alerts::LogAlerts,
        client::{Stripe, StripeAccount},
    },
    system::{SystemClock, UuidGenerator},
};
use secrecy::{ExposeSecret, SecretString};
use url::Url;

pub use backend_infra::postgres::migrator::MigrationError;

use crate::{
    client_address::ClientAddresses,
    rate_limit::RateLimiter,
    session::Cookies,
    settings::{AppEnv, Settings},
};

/// Why the server cannot start.
pub type StartError = Box<dyn Error + Send + Sync>;

/// The parts that tests replace.
pub struct Adapters {
    /// The database.
    pub pool: PgPool,
    /// Sends mail.
    pub emails: Arc<dyn EmailSender>,
    /// Google and GitHub.
    pub social: SocialProviders,
    /// Keeps files.
    pub files: Arc<dyn FileStorage>,
    /// Takes money.
    pub payments: Arc<dyn PaymentGateway>,
    /// The time.
    pub clock: Arc<dyn Clock>,
}

/// Everything that handlers use.
pub struct Container {
    /// Signing up, in and out.
    pub accounts: Accounts,
    /// Browsing and managing courses.
    pub courses: Courses,
    /// Learning in a course.
    pub learning: Learning,
    /// Getting courses.
    pub enrollments: Enrollments,
    /// Profiles of users.
    pub profiles: Profiles,
    /// Files.
    pub storage: Storage,
    /// Numbers for admins.
    pub dashboard: Dashboard,
    /// The time.
    pub clock: Arc<dyn Clock>,
    /// Which web addresses are ours.
    pub origins: TrustedOrigins,
    /// The start page of the web app.
    pub web: Url,
    /// How cookies are made.
    pub cookies: Cookies,
    /// Who a visitor is, by address.
    pub addresses: ClientAddresses,
    /// Absent in development, where tests sign in all the time.
    pub limiter: Option<RateLimiter>,
}

/// The use cases around accounts.
pub struct Accounts {
    /// Creates an account.
    pub sign_up: SignUp,
    /// Sends a code by email.
    pub send_code: SendCode,
    /// Confirms an address.
    pub verify_email: VerifyEmail,
    /// Signs in with a password.
    pub sign_in_with_password: SignInWithPassword,
    /// Signs in with a code.
    pub sign_in_with_code: SignInWithCode,
    /// Sends somebody to a provider.
    pub start_social_sign_in: StartSocialSignIn,
    /// Signs in somebody who comes back.
    pub finish_social_sign_in: FinishSocialSignIn,
    /// Sets a new password.
    pub reset_password: ResetPassword,
    /// Ends a session.
    pub sign_out: SignOut,
    /// Finds out who is asking.
    pub get_session: GetSession,
    /// Tells whether an address is taken.
    pub check_email_exists: CheckEmailExists,
}

impl Container {
    /// Builds the real server.
    ///
    /// # Errors
    ///
    /// When a setting cannot be used.
    pub fn build(settings: &Settings) -> Result<Self, StartError> {
        let adapters = Adapters {
            pool: connect(settings.database_url.expose_secret())?,
            emails: email_sender(settings)?,
            social: social_providers(settings)?,
            files: Arc::new(file_storage(settings)),
            payments: Arc::new(stripe(settings)?),
            clock: Arc::new(SystemClock),
        };
        Self::with(settings, adapters)
    }

    /// Builds a server around the given adapters.
    ///
    /// # Errors
    ///
    /// When the limits for requests make no sense, which would be a bug.
    pub fn with(settings: &Settings, adapters: Adapters) -> Result<Self, StartError> {
        let is_production = settings.app_env == AppEnv::Production;
        let origins = TrustedOrigins::new(settings.trusted_origins());
        let limiter = RateLimiter::new().ok_or("the rate limit is not valid")?;
        Ok(Self {
            clock: adapters.clock.clone(),
            courses: Courses::new(&adapters),
            learning: Learning::new(&adapters.pool),
            enrollments: Enrollments::new(&adapters),
            profiles: Profiles::new(&adapters),
            storage: Storage::new(&adapters),
            dashboard: Dashboard::new(&adapters),
            accounts: Accounts::new(adapters, origins.clone()),
            origins,
            web: settings.frontend_url.clone(),
            cookies: Cookies::new(is_production),
            addresses: ClientAddresses::new(settings.proxy_shared_secret.clone()),
            limiter: is_production.then_some(limiter),
        })
    }
}

impl Accounts {
    fn new(adapters: Adapters, origins: TrustedOrigins) -> Self {
        let Adapters {
            pool,
            emails,
            social,
            clock,
            ..
        } = adapters;
        let users = Arc::new(PgUserRepository::new(pool.clone()));
        let codes = Arc::new(PgCodeRepository::new(pool.clone()));
        let sessions = Arc::new(PgSessionRepository::new(pool));
        let secrets = Arc::new(RandomSecrets);
        let hasher = Arc::new(ScryptHasher::new());
        let ids = Arc::new(UuidGenerator);
        let passwords = PasswordChecker::new(users.clone(), hasher.clone());
        let checker = CodeChecker::new(codes.clone(), secrets.clone(), clock.clone());
        let starter = SessionStarter::new(sessions.clone(), secrets.clone(), clock.clone());
        Self {
            sign_up: SignUp::new(users.clone(), hasher.clone(), ids.clone()),
            send_code: SendCode::new(users.clone(), codes, secrets.clone(), emails, clock.clone()),
            verify_email: VerifyEmail::new(users.clone(), passwords.clone(), checker.clone()),
            sign_in_with_password: SignInWithPassword::new(passwords, starter.clone()),
            sign_in_with_code: SignInWithCode::new(users.clone(), checker.clone(), starter.clone()),
            start_social_sign_in: StartSocialSignIn::new(social.clone(), secrets.clone(), origins),
            finish_social_sign_in: FinishSocialSignIn::new(social, users.clone(), ids, starter),
            reset_password: ResetPassword::new(users.clone(), hasher, checker),
            sign_out: SignOut::new(sessions.clone(), secrets.clone()),
            get_session: GetSession::new(sessions, secrets, clock),
            check_email_exists: CheckEmailExists::new(users),
        }
    }
}

/// The use cases around courses.
pub struct Courses {
    /// The catalogue.
    pub list_courses: ListCourses,
    /// The page of a course.
    pub get_course: GetCourse,
    /// Courses in every status.
    pub list_admin_courses: ListAdminCourses,
    /// The courses that changed last.
    pub list_recent_courses: ListRecentCourses,
    /// A course for editing.
    pub get_admin_course: GetAdminCourse,
    /// Adds a course.
    pub create_course: CreateCourse,
    /// Edits a course.
    pub update_course: UpdateCourse,
    /// Removes a course.
    pub delete_course: DeleteCourse,
    /// Adds a chapter.
    pub create_chapter: CreateChapter,
    /// Removes a chapter.
    pub delete_chapter: DeleteChapter,
    /// Moves chapters.
    pub reorder_chapters: ReorderChapters,
    /// A lesson for editing.
    pub get_admin_lesson: GetAdminLesson,
    /// Adds a lesson.
    pub create_lesson: CreateLesson,
    /// Edits a lesson.
    pub update_lesson: UpdateLesson,
    /// Removes a lesson.
    pub delete_lesson: DeleteLesson,
    /// Moves lessons.
    pub reorder_lessons: ReorderLessons,
}

impl Courses {
    fn new(adapters: &Adapters) -> Self {
        let pool = &adapters.pool;
        let files = CourseFiles::new(adapters.files.clone(), file_cleaner(adapters));
        let reader = Arc::new(PgCourseReader::new(pool.clone()));
        let writer = Arc::new(PgCourseWriter::new(pool.clone()));
        let ids = Arc::new(UuidGenerator);
        Self {
            list_courses: ListCourses::new(reader.clone()),
            get_course: GetCourse::new(reader.clone()),
            list_admin_courses: ListAdminCourses::new(reader.clone()),
            list_recent_courses: ListRecentCourses::new(reader.clone()),
            get_admin_course: GetAdminCourse::new(reader.clone()),
            create_course: CreateCourse::new(reader.clone(), writer.clone(), ids.clone()),
            update_course: UpdateCourse::new(reader.clone(), writer.clone(), files.clone()),
            delete_course: DeleteCourse::new(writer.clone(), files.clone()),
            create_chapter: CreateChapter::new(writer.clone(), ids.clone()),
            delete_chapter: DeleteChapter::new(writer.clone(), files.clone()),
            reorder_chapters: ReorderChapters::new(writer.clone()),
            get_admin_lesson: GetAdminLesson::new(reader.clone()),
            create_lesson: CreateLesson::new(writer.clone(), ids),
            delete_lesson: DeleteLesson::new(writer.clone(), files.clone()),
            update_lesson: UpdateLesson::new(reader, writer.clone(), files),
            reorder_lessons: ReorderLessons::new(writer),
        }
    }
}

/// The use cases of learners.
pub struct Learning {
    /// The table of contents with the learner's progress.
    pub get_learner_course: GetLearnerCourse,
    /// The page of a lesson.
    pub get_lesson: GetLesson,
    /// Finishes a lesson.
    pub complete_lesson: CompleteLesson,
}

impl Learning {
    fn new(pool: &PgPool) -> Self {
        let courses = Arc::new(PgCourseReader::new(pool.clone()));
        let learning = Arc::new(PgLearningRepository::new(pool.clone()));
        Self {
            get_learner_course: GetLearnerCourse::new(
                courses.clone(),
                learning.clone(),
                learning.clone(),
            ),
            get_lesson: GetLesson::new(courses.clone(), learning.clone(), learning.clone()),
            complete_lesson: CompleteLesson::new(courses, learning.clone(), learning),
        }
    }
}

/// The use cases around enrollments.
pub struct Enrollments {
    /// Gets a course, or starts paying for it.
    pub start_enrollment: StartEnrollment,
    /// Comes back from paying.
    pub confirm_checkout: ConfirmCheckout,
    /// Hears from the provider.
    pub handle_payment_event: HandlePaymentEvent,
    /// Tells whether a learner has a course.
    pub check_enrollment: CheckEnrollment,
    /// The learner's courses.
    pub list_enrolled_courses: ListEnrolledCourses,
}

impl Enrollments {
    fn new(adapters: &Adapters) -> Self {
        let pool = &adapters.pool;
        let enrollments = Arc::new(PgEnrollmentRepository::new(pool.clone()));
        let customers = Arc::new(PgCustomerRepository::new(pool.clone()));
        let payments = adapters.payments.clone();
        let activator =
            CheckoutActivator::new(enrollments.clone(), customers.clone(), Arc::new(LogAlerts));
        Self {
            start_enrollment: StartEnrollment::new(
                Arc::new(PgCourseReader::new(pool.clone())),
                enrollments.clone(),
                customers,
                Arc::new(PgProfileRepository::new(pool.clone())),
                payments.clone(),
            ),
            confirm_checkout: ConfirmCheckout::new(payments.clone(), activator.clone()),
            handle_payment_event: HandlePaymentEvent::new(payments, activator),
            check_enrollment: CheckEnrollment::new(Arc::new(PgLearningRepository::new(
                pool.clone(),
            ))),
            list_enrolled_courses: ListEnrolledCourses::new(enrollments),
        }
    }
}

/// The use cases around profiles.
pub struct Profiles {
    /// Shows a profile.
    pub get_profile: GetProfile,
    /// Edits a profile.
    pub update_profile: UpdateProfile,
    /// Lists all users.
    pub list_users: ListUsers,
}

impl Profiles {
    fn new(adapters: &Adapters) -> Self {
        let profiles = Arc::new(PgProfileRepository::new(adapters.pool.clone()));
        Self {
            get_profile: GetProfile::new(profiles.clone()),
            update_profile: UpdateProfile::new(
                profiles.clone(),
                adapters.clock.clone(),
                file_cleaner(adapters),
            ),
            list_users: ListUsers::new(profiles),
        }
    }
}

/// The use cases around files.
pub struct Storage {
    /// Lets a browser upload a file.
    pub create_upload_url: CreateUploadUrl,
    /// Deletes a file.
    pub delete_file: DeleteFile,
}

impl Storage {
    fn new(adapters: &Adapters) -> Self {
        let files = adapters.files.clone();
        let usage = Arc::new(PgStorageUsage::new(adapters.pool.clone()));
        let profiles = Arc::new(PgProfileRepository::new(adapters.pool.clone()));
        Self {
            create_upload_url: CreateUploadUrl::new(
                files.clone(),
                Arc::new(PgUploadLog::new(adapters.pool.clone())),
                file_cleaner(adapters),
                Arc::new(UuidGenerator),
                adapters.clock.clone(),
            ),
            delete_file: DeleteFile::new(files, usage, profiles),
        }
    }
}

/// The use cases of the dashboard.
pub struct Dashboard {
    /// The totals.
    pub get_dashboard_stats: GetDashboardStats,
    /// The chart.
    pub get_enrollment_stats: GetEnrollmentStats,
}

impl Dashboard {
    fn new(adapters: &Adapters) -> Self {
        let reader = Arc::new(PgDashboardReader::new(adapters.pool.clone()));
        Self {
            get_dashboard_stats: GetDashboardStats::new(reader.clone()),
            get_enrollment_stats: GetEnrollmentStats::new(reader, adapters.clock.clone()),
        }
    }
}

fn file_cleaner(adapters: &Adapters) -> Arc<UnusedFileCleaner> {
    let usage = Arc::new(PgStorageUsage::new(adapters.pool.clone()));
    let uploads = Arc::new(PgUploadLog::new(adapters.pool.clone()));
    Arc::new(UnusedFileCleaner::new(
        adapters.files.clone(),
        usage,
        uploads,
    ))
}

fn file_storage(settings: &Settings) -> S3Storage {
    S3Storage::new(Bucket {
        name: settings.storage_bucket.clone(),
        region: settings.storage_region.clone(),
        endpoint: settings.storage_endpoint.clone(),
        access_key_id: settings.storage_access_key_id.clone(),
        secret_access_key: settings.storage_secret_access_key.clone(),
    })
}

fn stripe(settings: &Settings) -> Result<Stripe, StartError> {
    let account = StripeAccount {
        secret_key: settings.stripe_secret_key.clone(),
        webhook_secret: settings.stripe_webhook_secret.clone(),
        api: Stripe::api()?,
        web: settings.frontend_url.clone(),
    };
    Ok(Stripe::new(
        account,
        http_client::build()?,
        Arc::new(SystemClock),
    ))
}

fn email_sender(settings: &Settings) -> Result<Arc<dyn EmailSender>, StartError> {
    if settings.resend_api_key.expose_secret().starts_with("mock-") {
        return Ok(Arc::new(LogSender));
    }
    Ok(Arc::new(SmtpSender::new(
        resend(&settings.resend_api_key)?,
        &settings.email_from,
    )?))
}

fn social_providers(settings: &Settings) -> Result<SocialProviders, StartError> {
    let http = http_client::build()?;
    let app = |client_id: &str, client_secret: &SecretString, path| {
        Ok::<_, StartError>(OAuthApp {
            client_id: client_id.to_owned(),
            client_secret: client_secret.clone(),
            redirect_url: settings.api_base_url.join(path)?,
        })
    };
    let google = app(
        &settings.auth_google_client_id,
        &settings.auth_google_client_secret,
        "/api/auth/callback/google",
    )?;
    let github = app(
        &settings.auth_github_client_id,
        &settings.auth_github_client_secret,
        "/api/auth/callback/github",
    )?;
    let google: Arc<dyn SocialProvider> =
        Arc::new(Google::new(google, Google::endpoints()?, http.clone()));
    Ok(SocialProviders {
        google,
        github: Arc::new(GitHub::new(github, GitHub::endpoints()?, http)),
    })
}

/// What the `import_courses` command needs.
pub struct ImportTool {
    /// The names of the prepared courses.
    pub names: Vec<String>,
    /// Imports one of them.
    pub import_course: ImportCourse,
}

impl ImportTool {
    /// Reads the prepared courses below `folder`, and what people decided about them in the file
    /// `decisions`.
    ///
    /// # Errors
    ///
    /// When a setting cannot be used or a file cannot be read.
    pub fn new(settings: &Settings, folder: PathBuf, decisions: &Path) -> Result<Self, StartError> {
        let source = CourseFolder::new(folder, decisions).map_err(|error| error.detail)?;
        let pool = connect(settings.database_url.expose_secret())?;
        Ok(Self {
            names: source.names().map_err(|error| error.detail)?,
            import_course: ImportCourse::new(
                Arc::new(source),
                Arc::new(PgCourseImporter::new(pool)),
                Arc::new(file_storage(settings)),
            ),
        })
    }
}

/// Runs the `apply_course_translations` command with the texts in `file`.
///
/// # Errors
///
/// When the file cannot be read or does not fit the stored courses.
pub async fn apply_translations(
    database_url: &SecretString,
    file: &Path,
    options: TranslationOptions,
) -> Result<TranslationReport, StartError> {
    let wanted = read_translations(file).map_err(|error| error.detail)?;
    let pool = connect(database_url.expose_secret())?;
    let apply = ApplyTranslations::new(Arc::new(PgTranslationStore::new(pool)));
    let report = apply.execute(&wanted, options).await;
    report.map_err(|error| describe(&error).into())
}

/// All that is known about an error, for somebody at a command line.
#[must_use]
pub fn describe(error: &AppError) -> String {
    let cause = error.source.as_ref().map(|cause| format!(": {cause}"));
    format!(
        "{} ({}){}",
        error.detail,
        error.code,
        cause.unwrap_or_default()
    )
}

/// Runs new migrations.
///
/// # Errors
///
/// When the database does not answer, or a migration fails.
pub async fn migrate(database_url: &SecretString) -> Result<(), MigrationError> {
    migrator::run(&connect(database_url.expose_secret())?).await
}
