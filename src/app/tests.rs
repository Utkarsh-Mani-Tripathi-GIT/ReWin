//! Drives the real interface with a fake package manager. Nothing here touches the system.

use std::{
    fs,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

use egui_kittest::{Harness, kittest::Queryable};

use super::*;
use crate::{
    catalog::PackageVersion,
    winget::{InstallResult, VerifiedPackage},
};

struct FakePackages {
    result: InstallResult,
    installed: AtomicBool,
    installs: Mutex<Vec<String>>,
    /// When set, installs wait for a message, so a test can look at the app mid-install.
    hold: Mutex<Option<mpsc::Receiver<()>>>,
}

impl FakePackages {
    fn new(result: InstallResult) -> Arc<Self> {
        Arc::new(Self {
            result,
            installed: AtomicBool::new(false),
            installs: Mutex::default(),
            hold: Mutex::default(),
        })
    }

    fn installs(&self) -> Vec<String> {
        self.installs.lock().unwrap().clone()
    }
}

impl PackageManager for FakePackages {
    fn preflight(&self, id: &PackageId) -> Preflight {
        if self.installed.load(Ordering::SeqCst) {
            Preflight::AlreadyInstalled
        } else {
            Preflight::Ready(VerifiedPackage::for_tests(id.as_str(), "1.2.3"))
        }
    }

    fn is_installed(&self, _id: &PackageId) -> Result<bool, String> {
        Ok(self.installed.load(Ordering::SeqCst))
    }

    fn install(
        &self,
        id: &PackageId,
        version: &PackageVersion,
        on_output: &mut dyn FnMut(String),
    ) -> InstallResult {
        self.installs
            .lock()
            .unwrap()
            .push(format!("{id} {version}"));
        on_output("Downloading".to_owned());
        if let Some(hold) = &*self.hold.lock().unwrap() {
            hold.recv().unwrap();
        }
        self.result.clone()
    }
}

type App = Harness<'static, ReWinApp>;

fn start(name: &str, packages: &Arc<FakePackages>) -> App {
    let services = Services {
        catalog: Catalog::embedded().unwrap(),
        system: SystemInfo::for_tests(),
        packages: Arc::clone(packages) as Arc<dyn PackageManager>,
        history: History::for_tests(name),
        open: Box::new(|_| Ok(())),
    };
    let app = ReWinApp::new(&egui::Context::default(), services);
    let mut harness = Harness::builder()
        .with_size([1080.0, 1400.0])
        .build_ui_state(|ui, app: &mut ReWinApp| app.show(ui), app);
    harness.run_steps(3);
    harness
}

fn click(harness: &mut App, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(4);
}

fn wait_for(harness: &mut App, what: &str, done: impl Fn(&ReWinApp) -> bool) {
    for _ in 0..200 {
        harness.run_steps(1);
        if done(harness.state()) {
            harness.run_steps(2);
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    panic!("timed out waiting for {what}");
}

/// Goes from the catalog to a plan whose package has been checked.
fn plan_sharex(harness: &mut App) {
    click(harness, "Details: Screenshots and screen capture");
    click(harness, "Install ShareX");
    click(harness, "Go to your plan");
    wait_for(harness, "the package check", |app| {
        app.checks.values().all(|c| matches!(c, Check::Done(_)))
    });
}

fn finish(harness: &mut App) -> Outcome {
    wait_for(harness, "the install to finish", |app| {
        app.activity.as_ref().is_some_and(|a| a.outcome.is_some())
    });
    let history = &harness.state().services.history;
    let records = history.load().unwrap().records;
    fs::remove_file(history.path()).unwrap();
    assert_eq!(records.len(), 1);
    let shown = harness.state().activity.as_ref().unwrap().outcome.clone();
    assert_eq!(Some(&records[0].outcome), shown.as_ref());
    records[0].outcome.clone()
}

#[test]
fn installing_needs_the_box_ticked_and_the_button_pressed() {
    let packages = FakePackages::new(InstallResult::Completed);
    let mut harness = start("confirm", &packages);
    plan_sharex(&mut harness);
    click(&mut harness, "Review ShareX...");
    click(&mut harness, "Install now");
    assert!(packages.installs().is_empty(), "installed without consent");

    click(
        &mut harness,
        "I have read this and want to make this change",
    );
    assert!(
        packages.installs().is_empty(),
        "installed before the button"
    );

    packages.installed.store(true, Ordering::SeqCst);
    click(&mut harness, "Install now");
    assert_eq!(finish(&mut harness), Outcome::Succeeded);
    assert_eq!(packages.installs(), ["ShareX.ShareX 1.2.3"]);
}

#[test]
fn consent_does_not_carry_over_to_the_next_dialog() {
    let packages = FakePackages::new(InstallResult::Completed);
    let mut harness = start("fresh-consent", &packages);
    plan_sharex(&mut harness);
    click(&mut harness, "Review ShareX...");
    click(
        &mut harness,
        "I have read this and want to make this change",
    );
    click(&mut harness, "Cancel");
    click(&mut harness, "Review ShareX...");
    click(&mut harness, "Install now");
    assert!(packages.installs().is_empty());
}

#[test]
fn problems_are_not_shown_as_success() {
    let failed = FakePackages::new(InstallResult::Failed("no space".into()));
    let missing = FakePackages::new(InstallResult::Completed);
    for (name, packages) in [("failed", failed), ("missing", missing)] {
        let mut harness = start(name, &packages);
        plan_sharex(&mut harness);
        click(&mut harness, "Review ShareX...");
        click(
            &mut harness,
            "I have read this and want to make this change",
        );
        click(&mut harness, "Install now");
        let outcome = finish(&mut harness);
        assert!(
            matches!(
                (name, &outcome),
                ("failed", Outcome::Failed { .. }) | ("missing", Outcome::Unverified { .. })
            ),
            "{name}: {outcome:?}"
        );
    }
}

#[test]
fn a_second_change_waits_for_the_first() {
    let packages = FakePackages::new(InstallResult::Completed);
    let (release, hold) = mpsc::channel();
    *packages.hold.lock().unwrap() = Some(hold);
    let mut harness = start("one-at-a-time", &packages);
    plan_sharex(&mut harness);
    click(&mut harness, "Review ShareX...");
    click(
        &mut harness,
        "I have read this and want to make this change",
    );
    click(&mut harness, "Install now");
    wait_for(&mut harness, "the install to start", ReWinApp::is_changing);

    click(&mut harness, "Review ShareX...");
    assert!(harness.state().review.is_none());

    release.send(()).unwrap();
    finish(&mut harness);
    assert_eq!(packages.installs().len(), 1);
}

#[test]
fn research_only_entries_cannot_be_selected() {
    let packages = FakePackages::new(InstallResult::Completed);
    let mut harness = start("research", &packages);
    click(&mut harness, "Details: Taskbar");
    click(&mut harness, "Install ExplorerPatcher");
    click(&mut harness, "Disable or uninstall Taskbar");
    assert!(harness.state().selections.is_empty());
}

/// Writes pictures of the main screens for a person to look at:
/// `cargo test screenshots -- --ignored`
#[test]
#[ignore = "writes images to target/screenshots"]
fn screenshots() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/target/screenshots");
    fs::create_dir_all(directory).unwrap();
    let packages = FakePackages::new(InstallResult::Completed);
    let mut harness = start("screenshots", &packages);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        theme::apply(&harness.ctx);
        harness.ctx.set_theme(theme);
        harness.set_size(egui::vec2(1080.0, 760.0));
        harness.state_mut().page = Page::Catalog;
        harness.state_mut().selections = Selections::default();
        harness.run_steps(4);
        let save = |harness: &mut App, name: &str| {
            let image = harness.render().unwrap();
            let path = format!("{directory}/{theme:?}-{name}.png");
            image.save(path).unwrap();
        };
        save(&mut harness, "catalog");
        plan_sharex(&mut harness);
        save(&mut harness, "plan");
        click(&mut harness, "Review ShareX...");
        save(&mut harness, "confirm");
        click(&mut harness, "Cancel");
        harness.state_mut().page = Page::Feature("shell.taskbar".to_owned());
        harness.run_steps(4);
        save(&mut harness, "research-only");
    }
}
