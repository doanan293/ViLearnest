# Test admin of the live site

A lasting account with the role `admin` on <https://vilearnest.vercel.app>, to try things after a release.

This repository is public, so the address and the password are not in it. They are on the owner's
computer in `~/.config/vilearnest/live-admin.env`, as `LIVE_ADMIN_EMAIL` and `LIVE_ADMIN_PASSWORD`:

```sh
set -a; . ~/.config/vilearnest/live-admin.env; set +a
```

- Sign in with the password. The address receives no mail, so codes and "forgot password" do not work
- Make only drafts, with `live-check` in the slug: visitors do not see them
- Delete them afterwards, on the page of the course. That also deletes their files
- Never change the courses or users that are really there
- Do not print the password, and do not copy it into the repository

If the file is lost or somebody else saw it, delete the account and make a new one: sign up on the
site, then run this in the SQL editor of the database:

```sql
UPDATE "user" SET role = 'admin', "emailVerified" = true WHERE email = '<the new address>';
```
