// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_renders_control_stanza_and_dpkg_queries() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos_linux_debian");

    // Act
    let help = Command::new(bin).arg("--help").output().expect("help");
    let no_args = Command::new(bin).output().expect("no args");
    let ctrl = Command::new(bin)
        .args([
            "control",
            "sigma-core",
            "1.0.0-1",
            "amd64",
            "SigmaOS Team <dev@sigmaos.invalid>",
            "Core meta package",
        ])
        .output()
        .expect("control");
    let query = Command::new(bin)
        .args(["query", "sigma-core"])
        .output()
        .expect("query");

    // Assert
    assert!(help.status.success());
    assert_eq!(no_args.status.code(), Some(2));
    assert!(ctrl.status.success());
    let stanza = String::from_utf8_lossy(&ctrl.stdout);
    assert!(stanza.contains("Package: sigma-core"), "stanza={stanza}");
    assert!(stanza.contains("Architecture: amd64"), "stanza={stanza}");
    assert!(query.status.success());
    let qout = String::from_utf8_lossy(&query.stdout);
    assert!(qout.contains("dpkg -s sigma-core"), "query={qout}");
}
