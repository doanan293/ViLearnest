/** @jest-environment node */
import { signClientAddress } from "@/lib/api/client-address";

const now = 1_800_000_000_500;

describe("signClientAddress", () => {
  it("signs the visitor's address the way the API checks it", () => {
    const headers = new Headers({ "x-forwarded-for": "203.0.113.9, 10.0.0.1" });

    // printf '203.0.113.9 1800000000' | openssl dgst -sha256 -hmac right
    expect(signClientAddress(headers, "right", now)).toBe(
      "203.0.113.9 1800000000 0935d51b528add8a364f5178b96b7a468ce1ffeea23f166e920974c840935444",
    );
  });

  it("says nothing without an address", () => {
    expect(signClientAddress(new Headers(), "right", now)).toBeNull();
  });
});
