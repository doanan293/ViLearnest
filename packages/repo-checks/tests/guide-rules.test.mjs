import { expect, it } from "@jest/globals";
import { checkGuide, MAX_LINES } from "../src/guide-rules.mjs";

it("accepts rules that end with a known check", () => {
  const guide =
    "# Guide\n\n- One thing\n  over two lines [review]\n- Another [clippy, cargo-deny]\n";
  expect(checkGuide({ agents: "", guide })).toEqual([]);
});

it("rejects a rule without a check and a rule with an unknown check", () => {
  const guide = "- No check here\n- Made up [wishful]\n| A | row | |\n";
  expect(checkGuide({ agents: "", guide })).toHaveLength(3);
});

it("ignores code blocks and table headers", () => {
  const guide = "```\n- not a rule\n```\n\n| Head | Check |\n|---|---|\n| body | [review] |\n";
  expect(checkGuide({ agents: "", guide })).toEqual([]);
});

it("rejects files that grow too long", () => {
  expect(checkGuide({ agents: "\n".repeat(MAX_LINES), guide: "" })).toHaveLength(1);
});
