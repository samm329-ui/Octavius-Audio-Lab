import assert from "node:assert/strict";
import { test } from "node:test";
import { levelMatchGain } from "./levelMatch.ts";

test("attenuates louder original to match processed (-12 -> -14)", () => {
  const g = levelMatchGain(-12, -14, true);
  assert.ok(Math.abs(g - 0.7943) < 1e-3, `got ${g}`);
});

test("quieter original cannot be amplified above unity (-16 -> -14 clamps to 1)", () => {
  assert.equal(levelMatchGain(-16, -14, true), 1);
});

test("equal loudness is unity", () => {
  assert.equal(levelMatchGain(-14, -14, true), 1);
});

test("match off is always unity", () => {
  assert.equal(levelMatchGain(-12, -20, false), 1);
});

test("never below floor 0.05", () => {
  assert.equal(levelMatchGain(0, -40, true), 0.05);
});
