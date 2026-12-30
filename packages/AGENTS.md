# Shared packages

- A package never imports `apps/web/`, `backend/`, `services/` or `bruno/`
- `tsconfig`: compiler settings that every TypeScript workspace extends
- `repo-checks`: rules no popular tool covers. A new rule needs a test with a bad example
