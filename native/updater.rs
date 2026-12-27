//! Updates the app from its own GitHub releases, by running its installer again.
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn};
use objc2_foundation::NSString;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tauri::AppHandle;

const LATEST: &str = "https://github.com/rdcstarr/pake-orbit/releases/latest";
const INSTALLER: &str = "https://get.rec.tools/orbit";

const FIRST_CHECK: Duration = Duration::from_secs(6);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// Whether a version is being offered, so that two alerts never open for it.
static OFFERING: AtomicBool = AtomicBool::new(false);

/// Looks for a newer version shortly after launch and then every few hours, offering each one once.
pub fn watch(app: AppHandle) {
    thread::spawn(move || {
        let mut offered = String::new();
        thread::sleep(FIRST_CHECK);
        loop {
            if let Some(version) = newer_version(&app).ok().flatten() {
                if version != offered {
                    offer(&app, &version);
                    offered = version;
                }
            }
            thread::sleep(CHECK_EVERY);
        }
    });
}

/// Answers the menu's "Check for Updates…", saying so when there is nothing newer.
pub fn check(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || match newer_version(&app) {
        Ok(Some(_)) if OFFERING.load(Ordering::Acquire) => {
            let info = "The app will reopen when it is done.";
            ask(&app, "The update is being installed", info, &["OK"]);
        }
        Ok(Some(version)) => offer(&app, &version),
        Ok(None) => {
            let info = format!("{} is the latest version.", app.package_info().version);
            ask(&app, "You're up to date", &info, &["OK"]);
        }
        Err(reason) => {
            ask(&app, "Couldn't check for updates", &reason, &["OK"]);
        }
    });
}

/// The published version when it is newer than this one.
fn newer_version(app: &AppHandle) -> Result<Option<String>, String> {
    // The installer writes to /Applications: a copy run from elsewhere would reopen as old as it was.
    if !std::env::current_exe().is_ok_and(|path| path.starts_with("/Applications")) {
        return Err("Move the app to the Applications folder and open it from there.".to_string());
    }

    // The address redirects to /releases/tag/<version>, which needs no API call and meets no rate limit.
    let output = Command::new("/usr/bin/curl")
        .args([
            "-fsSI",
            "--max-time",
            "20",
            "-o",
            "/dev/null",
            "-w",
            "%{redirect_url}",
            LATEST,
        ])
        .output()
        .map_err(|error| error.to_string())?;
    let address = String::from_utf8_lossy(&output.stdout);
    let published = address
        .rsplit_once("/releases/tag/v")
        .and_then(|(_, version)| version.trim().parse().ok())
        .ok_or("GitHub did not answer. Check your connection and try again.")?;

    Ok((app.package_info().version < published).then(|| published.to_string()))
}

/// Offers a version and, when it is accepted, installs it and reopens the app.
fn offer(app: &AppHandle, version: &str) {
    if OFFERING.swap(true, Ordering::AcqRel) {
        return;
    }
    let info = format!(
        "You have {}. The app will install it and reopen.",
        app.package_info().version
    );
    if ask(
        app,
        &format!("Version {version} is available"),
        &info,
        &["Install & Relaunch", "Later"],
    ) {
        match install() {
            Ok(()) => app.restart(),
            Err(reason) => {
                ask(app, "The update was not installed", &reason, &["OK"]);
            }
        }
    }
    OFFERING.store(false, Ordering::Release);
}

/// Runs the installer, which replaces the app in /Applications while this one is still open.
fn install() -> Result<(), String> {
    let output = Command::new("/bin/bash")
        .args([
            "-c",
            &format!("set -o pipefail; curl -fsSL --max-time 20 {INSTALLER} | /bin/bash"),
        ])
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    // The installer's last line is its reason, after a coloured mark.
    let said = String::from_utf8_lossy(&output.stderr);
    let last = said.trim_end().lines().last().unwrap_or_default();
    let reason = last.rsplit("\u{1b}[0m ").next().unwrap_or_default();
    Err(format!("{reason}\n\nThe version you have still works."))
}

/// Shows a native alert and tells whether its first button was pressed. Called off the main thread.
fn ask(app: &AppHandle, title: &str, info: &str, buttons: &'static [&'static str]) -> bool {
    let (answer, answered) = mpsc::channel();
    let (title, info) = (title.to_owned(), info.to_owned());
    let shown = app.run_on_main_thread(move || {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(&title));
        alert.setInformativeText(&NSString::from_str(&info));
        for button in buttons {
            alert.addButtonWithTitle(&NSString::from_str(button));
        }
        let _ = answer.send(alert.runModal() == NSAlertFirstButtonReturn);
    });
    shown.is_ok() && answered.recv().unwrap_or(false)
}
