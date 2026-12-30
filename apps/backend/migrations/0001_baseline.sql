-- The whole schema as the eight Drizzle migrations left it. `migrate --adopt` marks this file as
-- applied on a database that already has it.


CREATE TYPE public."CourseLevel" AS ENUM (
    'Beginner',
    'Intermediate',
    'Advanced'
);

CREATE TYPE public."CourseStatus" AS ENUM (
    'Draft',
    'Published',
    'Archived'
);

CREATE TYPE public."EnrollmentStatus" AS ENUM (
    'Pending',
    'Active',
    'Cancelled'
);

CREATE FUNCTION public.set_updated_at() RETURNS trigger
    LANGUAGE plpgsql
    AS $$
BEGIN
  NEW."updatedAt" = now();
  RETURN NEW;
END;
$$;

CREATE TABLE public."Chapter" (
    id text NOT NULL,
    "position" integer NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "courseId" text NOT NULL,
    "titleEn" text,
    "titleVi" text,
    CONSTRAINT "Chapter_title_required" CHECK ((COALESCE(NULLIF(TRIM(BOTH FROM "titleEn"), ''::text), NULLIF(TRIM(BOTH FROM "titleVi"), ''::text)) IS NOT NULL))
);

CREATE TABLE public."Course" (
    id text NOT NULL,
    "fileKey" text NOT NULL,
    price integer NOT NULL,
    duration integer NOT NULL,
    level public."CourseLevel" DEFAULT 'Beginner'::public."CourseLevel" NOT NULL,
    "stripePriceId" text NOT NULL,
    category text NOT NULL,
    slug text NOT NULL,
    status public."CourseStatus" DEFAULT 'Draft'::public."CourseStatus" NOT NULL,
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

CREATE TABLE public."Enrollment" (
    id text NOT NULL,
    amount integer NOT NULL,
    status public."EnrollmentStatus" DEFAULT 'Pending'::public."EnrollmentStatus" NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "courseId" text NOT NULL,
    "userId" text NOT NULL
);

CREATE TABLE public."Lesson" (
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

CREATE TABLE public."LessonProgess" (
    id text NOT NULL,
    completed boolean DEFAULT false NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "userId" text NOT NULL,
    "lessonId" text NOT NULL
);

CREATE TABLE public.account (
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

CREATE TABLE public.session (
    id text NOT NULL,
    "expiresAt" timestamp without time zone NOT NULL,
    token text NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL,
    "ipAddress" text,
    "userAgent" text,
    "userId" text NOT NULL,
    "impersonatedBy" text
);

CREATE TABLE public."user" (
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

CREATE TABLE public.user_profile (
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

CREATE TABLE public.verification (
    id text NOT NULL,
    identifier text NOT NULL,
    value text NOT NULL,
    "expiresAt" timestamp without time zone NOT NULL,
    "createdAt" timestamp without time zone DEFAULT now() NOT NULL,
    "updatedAt" timestamp without time zone DEFAULT now() NOT NULL
);

ALTER TABLE ONLY public."Chapter"
    ADD CONSTRAINT "Chapter_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY public."Course"
    ADD CONSTRAINT "Course_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY public."Enrollment"
    ADD CONSTRAINT "Enrollment_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY public."LessonProgess"
    ADD CONSTRAINT "LessonProgess_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY public."Lesson"
    ADD CONSTRAINT "Lesson_pkey" PRIMARY KEY (id);

ALTER TABLE ONLY public.account
    ADD CONSTRAINT account_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.session
    ADD CONSTRAINT session_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public."user"
    ADD CONSTRAINT user_pkey PRIMARY KEY (id);

ALTER TABLE ONLY public.user_profile
    ADD CONSTRAINT user_profile_pkey PRIMARY KEY ("userId");

ALTER TABLE ONLY public.verification
    ADD CONSTRAINT verification_pkey PRIMARY KEY (id);

CREATE UNIQUE INDEX "Course_slug_key" ON public."Course" USING btree (slug);

CREATE UNIQUE INDEX "Course_stripePriceId_key" ON public."Course" USING btree ("stripePriceId");

CREATE UNIQUE INDEX "Enrollment_userId_courseId_key" ON public."Enrollment" USING btree ("userId", "courseId");

CREATE UNIQUE INDEX "LessonProgess_userId_lessonId_key" ON public."LessonProgess" USING btree ("userId", "lessonId");

CREATE INDEX "account_userId_idx" ON public.account USING btree ("userId");

CREATE UNIQUE INDEX session_token_key ON public.session USING btree (token);

CREATE INDEX "session_userId_idx" ON public.session USING btree ("userId");

CREATE UNIQUE INDEX user_email_key ON public."user" USING btree (email);

CREATE INDEX verification_identifier_idx ON public.verification USING btree (identifier);

CREATE TRIGGER "Chapter_set_updated_at" BEFORE UPDATE ON public."Chapter" FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER "Course_set_updated_at" BEFORE UPDATE ON public."Course" FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER "Enrollment_set_updated_at" BEFORE UPDATE ON public."Enrollment" FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER "LessonProgess_set_updated_at" BEFORE UPDATE ON public."LessonProgess" FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER "Lesson_set_updated_at" BEFORE UPDATE ON public."Lesson" FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER account_set_updated_at BEFORE UPDATE ON public.account FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER session_set_updated_at BEFORE UPDATE ON public.session FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER user_profile_set_updated_at BEFORE UPDATE ON public.user_profile FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER user_set_updated_at BEFORE UPDATE ON public."user" FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

CREATE TRIGGER verification_set_updated_at BEFORE UPDATE ON public.verification FOR EACH ROW EXECUTE FUNCTION public.set_updated_at();

ALTER TABLE ONLY public."Chapter"
    ADD CONSTRAINT "Chapter_courseId_Course_id_fk" FOREIGN KEY ("courseId") REFERENCES public."Course"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public."Course"
    ADD CONSTRAINT "Course_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES public."user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public."Enrollment"
    ADD CONSTRAINT "Enrollment_courseId_Course_id_fk" FOREIGN KEY ("courseId") REFERENCES public."Course"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public."Enrollment"
    ADD CONSTRAINT "Enrollment_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES public."user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public."LessonProgess"
    ADD CONSTRAINT "LessonProgess_lessonId_Lesson_id_fk" FOREIGN KEY ("lessonId") REFERENCES public."Lesson"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public."LessonProgess"
    ADD CONSTRAINT "LessonProgess_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES public."user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public."Lesson"
    ADD CONSTRAINT "Lesson_chapterId_Chapter_id_fk" FOREIGN KEY ("chapterId") REFERENCES public."Chapter"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.account
    ADD CONSTRAINT "account_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES public."user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.session
    ADD CONSTRAINT "session_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES public."user"(id) ON DELETE CASCADE;

ALTER TABLE ONLY public.user_profile
    ADD CONSTRAINT "user_profile_userId_user_id_fk" FOREIGN KEY ("userId") REFERENCES public."user"(id) ON DELETE CASCADE;
