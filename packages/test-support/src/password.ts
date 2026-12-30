import { randomBytes, type ScryptOptions, scrypt } from "node:crypto";
import { promisify } from "node:util";

const SALT_BYTES = 16;
const KEY_BYTES = 64;
const MEMORY = 64 * 1024 * 1024;
/** The settings of Better Auth, which made the stored passwords. */
const SETTINGS: ScryptOptions = { N: 16_384, r: 16, p: 1, maxmem: MEMORY };

const derive = promisify<string, string, number, ScryptOptions, Buffer>(scrypt);

/** Hashes a password in the form that the API stores: `<salt>:<key>`, both hexadecimal. */
export async function hashPassword(
  password: string,
  salt = randomBytes(SALT_BYTES).toString("hex"),
): Promise<string> {
  const key = await derive(password.normalize("NFKC"), salt, KEY_BYTES, SETTINGS);
  return `${salt}:${key.toString("hex")}`;
}
