const TEST_NAME = /(?:^|[_-])test(?:$|[_-])/i;

/**
 * Reads `TEST_DATABASE_URL`. Throws unless the name of the database says that it is for tests, so
 * that fixtures never reach a database with real people in it.
 */
export function requireTestDatabaseUrl(env: NodeJS.ProcessEnv = process.env): string {
  const url = env.TEST_DATABASE_URL?.trim();
  if (!url) throw new Error("TEST_DATABASE_URL must point to a database for tests");
  // The address is not repeated: it can hold a password.
  if (!URL.canParse(url)) throw new Error("TEST_DATABASE_URL is not an address");
  if (!TEST_NAME.test(decodeURIComponent(new URL(url).pathname.slice(1)))) {
    throw new Error("The database in TEST_DATABASE_URL must have the word 'test' in its name");
  }
  return url;
}
