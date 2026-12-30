-- Only adds, so the old API keeps working on this schema.

-- Sessions of the Rust API. Only the hash of the cookie's token is stored.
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

-- Money in cents. `amount` keeps its old mixed meaning until release 2.
ALTER TABLE "Enrollment" ADD COLUMN "amountMinor" integer;
ALTER TABLE "Enrollment" ADD COLUMN "checkoutId" text;

CREATE INDEX "Chapter_courseId_idx" ON "Chapter" ("courseId");
CREATE INDEX "Lesson_chapterId_idx" ON "Lesson" ("chapterId");
CREATE INDEX "Enrollment_courseId_idx" ON "Enrollment" ("courseId");
