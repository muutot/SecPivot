import assert from "node:assert/strict";
import ts from "typescript";

const fieldKeyboardHeader =
  "function onFieldKeydown(event: KeyboardEvent, target: EditTarget): void {\n";

export const approvedFieldKeyboardGuard = [
  "    if (event.target instanceof Element && event.currentTarget instanceof Element) {",
  "      const control = event.target.closest(",
  '        \'button, a[href], input, select, textarea, [role="button"], [role="link"], [contenteditable="true"], [contenteditable=""]\',',
  "      );",
  "      if (control && control !== event.currentTarget && event.currentTarget.contains(control))",
  "        return;",
  "    }",
  "",
].join("\n");

export const originalFieldKeyboardHandler = [
  fieldKeyboardHeader.trimEnd(),
  '    if (event.key === "Enter" || event.key === " ") {',
  "      event.preventDefault();",
  "      void startEdit(target);",
  "    }",
  "  }",
].join("\n");

export const approvedFieldKeyboardHandler = originalFieldKeyboardHandler.replace(
  fieldKeyboardHeader,
  fieldKeyboardHeader + approvedFieldKeyboardGuard,
);

function completeFieldKeyboardDeclaration(componentText) {
  const scripts = Array.from(componentText.matchAll(/<script lang="ts">([^]*?)<\/script>/g));
  assert.equal(scripts.length, 1, "One complete production detail TypeScript script");
  const script = scripts[0];
  const source = ts.createSourceFile("EntryDetail.ts", script[1], ts.ScriptTarget.Latest, true);
  assert.equal(source.parseDiagnostics.length, 0, "Complete detail script parses without recovery");
  const matches = source.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "onFieldKeydown",
  );
  assert.equal(matches.length, 1, "One complete top-level production field keyboard function");
  assert.ok(matches[0].body, "Complete production field keyboard function body");
  const scriptStart = script.index + '<script lang="ts">'.length;
  const start = scriptStart + matches[0].getStart(source);
  const end = scriptStart + matches[0].end;
  assert.ok(start >= scriptStart && end <= scriptStart + script[1].length);
  return { text: matches[0].getText(source), start, end };
}

export function readCompleteFieldKeyboardHandler(componentText) {
  return completeFieldKeyboardDeclaration(componentText).text;
}

// Only the exact complete approved function may expose the old frozen view.
// Every other script/markup/style byte survives this bounded slice unchanged.
export function restoreApprovedFieldKeyboardGuard(componentText, { requireGuard = false } = {}) {
  const declaration = completeFieldKeyboardDeclaration(componentText);
  const occurrences = componentText.split(approvedFieldKeyboardGuard).length - 1;
  if (declaration.text === originalFieldKeyboardHandler) {
    assert.equal(
      requireGuard,
      false,
      "The current production detail must contain the approved guard",
    );
    assert.equal(occurrences, 0, "No approved guard may appear outside its complete function");
    return componentText;
  }
  assert.equal(
    declaration.text,
    approvedFieldKeyboardHandler,
    "Only the exact complete field keyboard ownership guard is an approved frozen seam",
  );
  assert.equal(occurrences, 1, "One globally unique approved keyboard guard");
  const start = declaration.start + fieldKeyboardHeader.length;
  const end = start + approvedFieldKeyboardGuard.length;
  assert.ok(start > declaration.start && end < declaration.end);
  assert.equal(componentText.slice(start, end), approvedFieldKeyboardGuard);
  return componentText.slice(0, start) + componentText.slice(end);
}
