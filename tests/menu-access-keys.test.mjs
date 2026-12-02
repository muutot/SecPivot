import test from "node:test";
import assert from "node:assert/strict";
import { assignMenuAccessKeys } from "../src/lib/utils/menu-access-keys.ts";

test("ASCII access allocation preserves label text, case-insensitive identities, digits and ampersands", () => {
  const labels = ["&Alpha", "ALPHA", "a&l", "123", "1&2", "項目😀Z", "<b>B</b>"];
  assert.deepEqual(assignMenuAccessKeys(labels.map((label) => ({ label }))), [
    { key: "a", index: 1 },
    { key: "l", index: 1 },
    undefined,
    { key: "1", index: 0 },
    { key: "2", index: 2 },
    { key: "z", index: 4 },
    { key: "b", index: 1 },
  ]);
  assert.deepEqual(labels, ["&Alpha", "ALPHA", "a&l", "123", "1&2", "項目😀Z", "<b>B</b>"]);
});

test("enabled sibling levels have independent allocation and disabled rows consume no key", () => {
  const rows = [
    { label: "Alpha", disabled: true },
    { label: "Alpha" },
    { label: "Apple" },
    { label: "中😀" },
  ];
  assert.deepEqual(assignMenuAccessKeys(rows), [
    undefined,
    { key: "a", index: 0 },
    { key: "p", index: 1 },
    undefined,
  ]);
  assert.deepEqual(assignMenuAccessKeys([{ label: "Alpha" }]), [{ key: "a", index: 0 }]);
});

test("label scan has exact 4096 UTF16 boundary and all 36 ASCII keys exhaust without fallback", () => {
  assert.deepEqual(assignMenuAccessKeys([{ label: "中".repeat(4095) + "A" }]), [
    { key: "a", index: 4095 },
  ]);
  assert.deepEqual(assignMenuAccessKeys([{ label: "中".repeat(4096) + "A" }]), [undefined]);
  const alphabet = "abcdefghijklmnopqrstuvwxyz0123456789";
  const rows = [...alphabet].map((label) => ({ label }));
  assert.deepEqual(assignMenuAccessKeys([...rows, { label: alphabet }]), [
    ...[...alphabet].map((key) => ({ key, index: 0 })),
    undefined,
  ]);
});
