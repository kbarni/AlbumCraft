use std::process::Command;

#[test]
fn version_works_without_a_window() {
    let output = Command::new(env!("CARGO_BIN_EXE_albumcraft"))
        .arg("--version")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        concat!("AlbumCraft ", env!("CARGO_PKG_VERSION"))
    );
}

// A real event-loop error without a panic. Isolate the child's data and never open a display.
#[cfg(target_os = "linux")]
#[test]
fn failed_window_setup_leaves_a_diagnostic() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("AlbumCraft");
    let mut app = Command::new(env!("CARGO_BIN_EXE_albumcraft"));
    app.env("XDG_DATA_HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("XDG_CACHE_HOME", dir.path())
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET");
    let output = app.output().unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let log = std::fs::read_to_string(data.join("startup.log")).unwrap();
    assert!(
        log.contains(concat!("AlbumCraft ", env!("CARGO_PKG_VERSION"))),
        "{log}"
    );
    assert!(
        log.contains("window setup") && log.contains("DISPLAY"),
        "{log}"
    );
    assert!(!log.contains("os error at "), "{log}");
    assert!(!data.join("crashed").exists());
    assert!(!data.join("crash.log").exists());

    // Even when the log cannot be written the program must return the original failure.
    let blocked = dir.path().join("file");
    std::fs::File::create(&blocked).unwrap();
    let retry = app.env("XDG_DATA_HOME", blocked).output().unwrap();
    assert_eq!(retry.status, output.status);
    assert!(
        String::from_utf8_lossy(&retry.stderr).contains("DISPLAY"),
        "{retry:?}"
    );
}
