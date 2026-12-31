-- Every address that was given out for an upload. It limits how much a learner uploads, and finds the
-- files of forms that nobody saved. A row goes when its file was looked at. There is no foreign key:
-- the files of a deleted user must still be found.
CREATE TABLE "Upload" (
    key text PRIMARY KEY,
    "userId" text NOT NULL,
    "createdAt" timestamp NOT NULL
);
CREATE INDEX "Upload_createdAt_idx" ON "Upload" ("createdAt");
CREATE INDEX "Upload_userId_createdAt_idx" ON "Upload" ("userId", "createdAt");
