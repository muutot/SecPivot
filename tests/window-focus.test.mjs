import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import test from "node:test";

test("actual drop-to-back command isolates main window and preserves native result", () => {
  const source = readFileSync("src-tauri/src/commands/window.rs", "utf8");
  const command = source.match(/pub\(crate\) fn drop_main_window_to_back[\s\S]*?\n\}/)[0];
  const lib = readFileSync("src-tauri/src/lib.rs", "utf8");
  assert.match(lib, /#\[cfg\(desktop\)\]\s+commands::drop_main_window_to_back,/);
  const fixture = `
use std::{cell::Cell,rc::Rc};
mod tauri {
    use super::*;
    pub struct WebviewWindow {pub label: String, pub calls: Rc<Cell<usize>>, pub result: Result<bool,String>}
    impl WebviewWindow {pub fn label(&self)->&str{&self.label}}
}
mod platform {pub mod focus {
    pub fn drop_main_to_back(window:&crate::tauri::WebviewWindow)->Result<bool,String>{
        window.calls.set(window.calls.get()+1);
        window.result.clone()
    }
}}
${command}
#[test] fn main_preserves_accepted_refused_and_unavailable_results(){
    for result in [Ok(true),Ok(false),Err("WINDOW_ACTION_UNAVAILABLE".into())]{
        let calls=Rc::new(Cell::new(0));
        let window=tauri::WebviewWindow{label:"main".into(),calls:calls.clone(),result:result.clone()};
        assert_eq!(drop_main_window_to_back(window),result);
        assert_eq!(calls.get(),1);
    }
}
#[test] fn foreign_window_never_reaches_native_focus_adapter(){
    for label in ["settings","tcato","", "Main"]{
        let calls=Rc::new(Cell::new(0));
        let window=tauri::WebviewWindow{label:label.into(),calls:calls.clone(),result:Ok(true)};
        assert_eq!(drop_main_window_to_back(window),Err("WINDOW_ACTION_UNAVAILABLE".into()));
        assert_eq!(calls.get(),0);
    }
}
`;
  const root = mkdtempSync(join(tmpdir(), "secpivot-window-focus-"));
  try {
    const path = join(root, "fixture.rs");
    const executable = join(root, process.platform === "win32" ? "fixture.exe" : "fixture");
    writeFileSync(path, fixture);
    const build = spawnSync("rustc", ["--edition=2021", "--test", path, "-o", executable], {
      encoding: "utf8",
    });
    assert.equal(build.status, 0, build.stderr);
    const run = spawnSync(executable, [], { encoding: "utf8" });
    assert.equal(run.status, 0, run.stdout + run.stderr);
    assert.match(run.stdout, /2 passed; 0 failed/);
  } finally {
    const absolute = resolve(root);
    assert.ok(absolute.startsWith(resolve(tmpdir()) + sep));
    rmSync(absolute, { recursive: true, force: true });
  }
});
