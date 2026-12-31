-- How many codes an address got since `countedFrom`, so that nobody can ask for new guesses all day.
ALTER TABLE "EmailCode"
    ADD COLUMN "sentCount" integer DEFAULT 1 NOT NULL,
    ADD COLUMN "countedFrom" timestamp DEFAULT now() NOT NULL;

-- When the learner got the course. `createdAt` is when they first went to pay for it.
ALTER TABLE "Enrollment" ADD COLUMN "activatedAt" timestamp;
UPDATE "Enrollment" SET "activatedAt" = "createdAt" WHERE status = 'Active';
