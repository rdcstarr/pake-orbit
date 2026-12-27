// Pake has no way to update the app it builds. This adds native/updater.rs to its
// sources, a "Check for Updates…" item under the app's menu on macOS, and the
// check made after launch. The updater reads the version the release was tagged
// with and runs install.sh again, so an update is the same path as an install.
import { copyFileSync, readFileSync, writeFileSync } from 'node:fs';

const ROOT = 'node_modules/pake-cli/src-tauri';

// File, the text of Pake's anchored to, and what is written after it.
const INSERTS = [
  ['Cargo.toml', 'objc2-app-kit = { version = "0.3", features = ["NSApplication", ', '"NSAlert", "NSButton", "NSControl", "NSResponder", "NSView", '],
  ['src/app/mod.rs', 'pub mod setup;\n', '#[cfg(target_os = "macos")]\npub mod updater;\n'],
  [
    'src/app/menu.rs',
    `        Some("Pake"),
        Some(about_metadata),
    )?)?;
`,
    `    app_menu.append(&MenuItem::with_id(
        app,
        "check_for_updates",
        "Check for Updates…",
        true,
        None::<&str>,
    )?)?;
`,
  ],
  [
    'src/app/menu.rs',
    `pub fn handle_menu_click(app_handle: &AppHandle, id: &str) {
    match id {
`,
    `        "check_for_updates" => crate::app::updater::check(app_handle),
`,
  ],
  [
    'src/lib.rs',
    `                app::menu::set_app_menu(app.app_handle(), multi_window, _enable_find)?;
`,
    `                app::updater::watch(app.app_handle().clone());
`,
  ],
];

for (const [name, anchor, added] of INSERTS) {
  const file = `${ROOT}/${name}`;
  const source = readFileSync(file, 'utf8');

  // It must exist exactly once: a Pake upgrade that moves it has to fail the build
  // here, not ship an app that can no longer update itself.
  if (source.indexOf(anchor) < 0 || source.indexOf(anchor) !== source.lastIndexOf(anchor)) {
    console.error(`${file}: not shaped as pake 3.15.7 ships it — check the new file by hand`);
    process.exit(1);
  }
  writeFileSync(file, source.replace(anchor, () => anchor + added));
}

copyFileSync('native/updater.rs', `${ROOT}/src/app/updater.rs`);
console.log(`added the updater to ${ROOT}`);
