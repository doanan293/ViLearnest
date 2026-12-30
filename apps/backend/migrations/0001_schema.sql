CREATE TYPE "CourseLevel" AS ENUM (
    'Beginner',
    'Intermediate',
    'Advanced'
);

CREATE TYPE "CourseStatus" AS ENUM (
    'Draft',
    'Published',
    'Archived'
);

CREATE TYPE "EnrollmentStatus" AS ENUM (
    'Pending',
    'Active',
    'Cancelled'
);

CREATE FUNCTION set_updated_at() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
  NEW."updatedAt" = now();
  RETURN NEW;
END;
$$;

CREATE TABLE "Chapter" (
    id text NOT NULL,
    "position" integer NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "courseId" text NOT NULL,
    "titleEn" text,
    "titleVi" text,
    CONSTRAINT "Chapter_title_required" CHECK ((COALESCE(NULLIF(TRIM(BOTH FROM "titleEn"), ''::text), NULLIF(TRIM(BOTH FROM "titleVi"), ''::text)) IS NOT NULL))
);

CREATE TABLE "Course" (
    id text NOT NULL,
    "fileKey" text NOT NULL,
    price integer NOT NULL,
    duration integer NOT NULL,
    level "CourseLevel" DEFAULT 'Beginner'::"CourseLevel" NOT NULL,
    "stripePriceId" text NOT NULL,
    category text NOT NULL,
    slug text NOT NULL,
    status "CourseStatus" DEFAULT 'Draft'::"CourseStatus" NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "userId" text NOT NULL,
    "titleEn" text,
    "titleVi" text,
    "smallDescriptionEn" text,
    "smallDescriptionVi" text,
    "descriptionEn" text,
    "descriptionVi" text,
    CONSTRAINT "Course_title_required" CHECK ((COALESCE(NULLIF(TRIM(BOTH FROM "titleEn"), ''::text), NULLIF(TRIM(BOTH FROM "titleVi"), ''::text)) IS NOT NULL))
);

CREATE TABLE "Enrollment" (
    id text NOT NULL,
    -- What was paid, or will be, in cents.
    "amountMinor" integer NOT NULL,
    "checkoutId" text,
    status "EnrollmentStatus" DEFAULT 'Pending'::"EnrollmentStatus" NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "courseId" text NOT NULL,
    "userId" text NOT NULL
);

CREATE TABLE "Lesson" (
    id text NOT NULL,
    "thumbnailKey" text,
    "videoKey" text,
    "position" integer NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "chapterId" text NOT NULL,
    "titleEn" text,
    "titleVi" text,
    "descriptionEn" text,
    "descriptionVi" text,
    CONSTRAINT "Lesson_title_required" CHECK ((COALESCE(NULLIF(TRIM(BOTH FROM "titleEn"), ''::text), NULLIF(TRIM(BOTH FROM "titleVi"), ''::text)) IS NOT NULL))
);

CREATE TABLE "LessonProgess" (
    id text NOT NULL,
    completed boolean DEFAULT false NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "userId" text NOT NULL,
    "lessonId" text NOT NULL
);

CREATE TABLE account (
    id text NOT NULL,
    "accountId" text NOT NULL,
    "providerId" text NOT NULL,
    "userId" text NOT NULL,
    "accessToken" text,
    "refreshToken" text,
    "idToken" text,
    "accessTokenExpiresAt" timestamp without time zone,
    "refreshTokenExpiresAt" timestamp without time zone,
    scope text,
    password text,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL
);

CREATE TABLE "user" (
    id text NOT NULL,
    name text NOT NULL,
    email text NOT NULL,
    "emailVerified" boolean DEFAULT false NOT NULL,
    image text,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "stripeCustomerId" text,
    role text,
    banned boolean DEFAULT false,
    "banReason" text,
    "banExpires" timestamp without time zone
);

CREATE TABLE user_profile (
    "userId" text NOT NULL,
    "dateOfBirth" timestamp without time zone,
    gender text,
    "phoneNumber" text,
    "phoneVerified" boolean DEFAULT false NOT NULL,
    country text,
    province text,
    district text,
    ward text,
    "addressLine" text,
    bio text,
    "facebookUrl" text,
    "linkedinUrl" text,
    "githubUrl" text,
    "websiteUrl" text,
    occupation text,
    organization text,
    education text,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY "Chapter"
    ADD CONSTRAINT "Chapter_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY "Course"
    ADD CONSTRAINT "Course_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY "Enrollment"
    ADD CONSTRAINT "Enrollment_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY "LessonProgess"
    ADD CONSTRAINT "LessonProgess_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY "Lesson"
    ADD CONSTRAINT "Lesson_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY account
    ADD CONSTRAINT account_pkey PRIMARY KEY (id);

ALTER TABLE ONLY "user"
    ADD CONSTRAINT user_pkey PRIMARY KEY (id);

ALTER TABLE ONLY user_profile
    ADD CONSTRAINT user_profile_pkey PRIMARY KEY ("userId");

CREATE UNIQUE INDEX "Course_slug_key" ON "Course" USING btree (slug);

CREATE UNIQUE INDEX "Course_stripePriceId_key" ON "Course" USING btree ("stripePriceId");

CREATE UNIQUE INDEX "Enrollment_userId_courseId_key" ON "Enrollment" USING btree ("userId", "courseId");

CREATE UNIQUE INDEX "LessonProgess_userId_lessonId_key" ON "LessonProgess" USING btree ("userId", "lessonId");

CREATE INDEX "account_userId_idx" ON account USING btree ("userId");

CREATE UNIQUE INDEX user_email_key ON "user" USING btree (email);

CREATE TRIGGER "Chapter_set_updated_at" BEFORE UPDATE ON "Chapter" FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER "Course_set_updated_at" BEFORE UPDATE ON "Course" FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER "Enrollment_set_updated_at" BEFORE UPDATE ON "Enrollment" FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER "LessonProgess_set_updated_at" BEFORE UPDATE ON "LessonProgess" FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER "Lesson_set_updated_at" BEFORE UPDATE ON "Lesson" FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER account_set_updated_at BEFORE UPDATE ON account FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER user_profile_set_updated_at BEFORE UPDATE ON user_profile FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TRIGGER user_set_updated_at BEFORE UPDATE ON "user" FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE ONLY "Chapter"
    ADD CONSTRAINT "Chapter_courseId_Course_id_fk" FOREIGN KEY ("courseId") REFERENCES "Course"(id) ON DELETE CASCADE;

ALTER TABLE ONLY "Course"
    ADD CONSTRAINT "Course_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES "user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY "Enrollment"
    ADD CONSTRAINT "Enrollment_courseId_Course_id_fk" FOREIGN KEY ("courseId") REFERENCES "Course"(id) ON DELETE CASCADE;

ALTER TABLE ONLY "Enrollment"
    ADD CONSTRAINT "Enrollment_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES "user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY "LessonProgess"
    ADD CONSTRAINT "LessonProgess_lessonId_Lesson_id_fk" FOREIGN KEY ("lessonId") REFERENCES "Lesson"(id) ON DELETE CASCADE;

ALTER TABLE ONLY "LessonProgess"
    ADD CONSTRAINT "LessonProgess_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES "user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY "Lesson"
    ADD CONSTRAINT "Lesson_chapterId_Chapter_id_fk" FOREIGN KEY ("chapterId") REFERENCES "Chapter"(id) ON DELETE CASCADE;

ALTER TABLE ONLY account
    ADD CONSTRAINT "account_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES "user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY user_profile
    ADD CONSTRAINT "user_profile_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES "user"(id) ON DELETE CASCADE;

-- Only the hash of the cookie's token is stored.
CREATE TABLE "UserSession" (
    "idHash" text PRIMARY KEY,
    "userId" text NOT NULL REFERENCES "user" (id) ON DELETE CASCADE,
    "createdAt" timestamp DEFAULT now() NOT NULL,
    "expiresAt" timestamp NOT NULL
);

CREATE INDEX "UserSession_userId_idx" ON "UserSession" ("userId");

-- One-time codes sent by email: at most one per address and purpose.
CREATE TABLE "EmailCode" (
    email text NOT NULL,
    purpose text NOT NULL,
    "codeHash" text NOT NULL,
    attempts integer DEFAULT 0 NOT NULL,
    "expiresAt" timestamp NOT NULL,
    PRIMARY KEY (email, purpose)
);

CREATE INDEX "Chapter_courseId_idx" ON "Chapter" ("courseId");
CREATE INDEX "Lesson_chapterId_idx" ON "Lesson" ("chapterId");
CREATE INDEX "Enrollment_courseId_idx" ON "Enrollment" ("courseId");
