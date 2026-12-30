type PasswordEnv = {
  BRUNO_TEST_PASSWORD?: string;
};

export function getBrunoPassword(env: PasswordEnv = process.env) {
  return env.BRUNO_TEST_PASSWORD?.trim() || "BrunoPass123!";
}
