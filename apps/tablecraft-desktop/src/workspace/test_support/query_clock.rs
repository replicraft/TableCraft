//! Real native Open with an injected clock shared by saved-query workflows.
use super::{app_harness, finish_reads};
use crate::workspace::Desktop;
use egui_kittest::Harness;
use std::{path::PathBuf, sync::Arc};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::Worker;
use tablecraft_testkit::support::expressions::clock::CountingClock;

pub(in crate::workspace) fn opened(
    original: &[u8],
    reading: ClockReading,
) -> (
    tempfile::TempDir,
    PathBuf,
    Arc<CountingClock>,
    Harness<'static, Desktop>,
) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("queries.accdb");
    std::fs::write(&path, original).unwrap();
    let clock = Arc::new(CountingClock::new(reading));
    let mut desktop = Desktop::new(egui::Context::default(), None);
    // NO_CLONE: The worker owns its injected provider independently of the
    // observer that counts calls across actual review, Save and guarded reopen.
    desktop.worker = Worker::with_query_clock(|| {}, clock.clone());
    // NO_CLONE: The real Open action owns a path after this helper returns;
    // the test retains its independent filesystem observation path.
    desktop.select_file(path.clone());
    desktop.open();
    let mut harness = app_harness(desktop);
    finish_reads(&mut harness);
    (directory, path, clock, harness)
}
