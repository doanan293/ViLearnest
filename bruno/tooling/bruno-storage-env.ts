type StorageEnv = Record<string, string | undefined>;

const requiredStorageVars = [
  "STORAGE_ACCESS_KEY_ID",
  "STORAGE_SECRET_ACCESS_KEY",
  "STORAGE_ENDPOINT",
  "STORAGE_REGION",
  "STORAGE_BUCKET",
] as const;

export function getMissingBrunoStorageEnv(env: StorageEnv = process.env) {
  return requiredStorageVars.filter((name) => !env[name]?.trim());
}

export function assertBrunoStorageEnv(env: StorageEnv = process.env) {
  const missing = getMissingBrunoStorageEnv(env);
  if (missing.length > 0) {
    throw new Error(`Bruno Phase B storage upload requires: ${missing.join(", ")}`);
  }
}
