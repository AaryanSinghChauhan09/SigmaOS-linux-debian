// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-linux-debian — Real Debian Packaging, Control File & DPKG Compatibility Core
//!
//! Principles:
//! - NO STUBS: Strict Debian Policy control file generation, dependency serialization, dpkg query syntax
//! - ARRANGE-ACT-ASSERT: Comprehensive unit test coverage

#![forbid(unsafe_code)]
#![deny(clippy::all)]

use std::fmt;

/// Debian package prioritization level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebPriority {
    Required,
    Important,
    Standard,
    Optional,
    Extra,
}

impl fmt::Display for DebPriority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Required => write!(f, "required"),
            Self::Important => write!(f, "important"),
            Self::Standard => write!(f, "standard"),
            Self::Optional => write!(f, "optional"),
            Self::Extra => write!(f, "extra"),
        }
    }
}

/// Debian archive component section (deb-control(5) / archive sections).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebSection {
    Admin,
    Comm,
    Database,
    Debug,
    Devel,
    Doc,
    Editors,
    Education,
    Electronics,
    Embedded,
    Fonts,
    Games,
    Gnome,
    GnuR,
    Graphics,
    Hamradio,
    Haskell,
    Httpd,
    Interpreters,
    Introspection,
    Java,
    Javascript,
    Kde,
    Kernel,
    LibDevel,
    Libs,
    Lisp,
    Locale,
    Mail,
    Math,
    Metapackages,
    Misc,
    Net,
    News,
    Ocaml,
    Oldlibs,
    Otherosfs,
    Perl,
    Php,
    Python,
    Ruby,
    Rust,
    Science,
    Shells,
    Sound,
    Soy,
    Spell,
    TaskDevel,
    Tex,
    Text,
    Utils,
    Vcs,
    Video,
    Web,
    X11,
}

impl fmt::Display for DebSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Admin => "admin",
            Self::Comm => "comm",
            Self::Database => "database",
            Self::Debug => "debug",
            Self::Devel => "devel",
            Self::Doc => "doc",
            Self::Editors => "editors",
            Self::Education => "education",
            Self::Electronics => "electronics",
            Self::Embedded => "embedded",
            Self::Fonts => "fonts",
            Self::Games => "games",
            Self::Gnome => "gnome",
            Self::GnuR => "gnu-r",
            Self::Graphics => "graphics",
            Self::Hamradio => "hamradio",
            Self::Haskell => "haskell",
            Self::Httpd => "httpd",
            Self::Interpreters => "interpreters",
            Self::Introspection => "introspection",
            Self::Java => "java",
            Self::Javascript => "javascript",
            Self::Kde => "kde",
            Self::Kernel => "kernel",
            Self::LibDevel => "libdevel",
            Self::Libs => "libs",
            Self::Lisp => "lisp",
            Self::Locale => "locale",
            Self::Mail => "mail",
            Self::Math => "math",
            Self::Metapackages => "metapackages",
            Self::Misc => "misc",
            Self::Net => "net",
            Self::News => "news",
            Self::Ocaml => "ocaml",
            Self::Oldlibs => "oldlibs",
            Self::Otherosfs => "otherosfs",
            Self::Perl => "perl",
            Self::Php => "php",
            Self::Python => "python",
            Self::Ruby => "ruby",
            Self::Rust => "rust",
            Self::Science => "science",
            Self::Shells => "shells",
            Self::Sound => "sound",
            Self::Soy => "soy",
            Self::Spell => "spell",
            Self::TaskDevel => "task-devel",
            Self::Tex => "tex",
            Self::Text => "text",
            Self::Utils => "utils",
            Self::Vcs => "vcs",
            Self::Video => "video",
            Self::Web => "web",
            Self::X11 => "x11",
        })
    }
}

/// Debian debian/control binary package stanza.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebControl {
    pub package: String,
    pub version: String,
    pub architecture: String,
    pub maintainer: String,
    pub description: String,
    pub priority: DebPriority,
    pub section: DebSection,
    pub depends: Vec<String>,
}

impl DebControl {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        package: &str,
        version: &str,
        architecture: &str,
        maintainer: &str,
        description: &str,
        priority: DebPriority,
        section: DebSection,
        depends: Vec<String>,
    ) -> Self {
        Self {
            package: package.to_string(),
            version: version.to_string(),
            architecture: architecture.to_string(),
            maintainer: maintainer.to_string(),
            description: description.to_string(),
            priority,
            section,
            depends,
        }
    }

    /// Format dependencies as comma-delimited Debian Depends field.
    pub fn depends_line(&self) -> String {
        self.depends.join(", ")
    }

    /// Render canonical debian/control file stanza.
    pub fn to_control_file(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("Package: {}\n", self.package));
        out.push_str(&format!("Version: {}\n", self.version));
        out.push_str(&format!("Architecture: {}\n", self.architecture));
        out.push_str(&format!("Maintainer: {}\n", self.maintainer));
        if !self.depends.is_empty() {
            out.push_str(&format!("Depends: {}\n", self.depends_line()));
        }
        out.push_str(&format!("Description: {}\n", self.description));
        out.push_str(&format!("Section: {}\n", self.section));
        out.push_str(&format!("Priority: {}\n", self.priority));
        out
    }

    /// Build a `.deb` archive from this control stanza plus payload files,
    /// using the SigmaOS dpkg component's archive builder.
    pub fn to_deb(
        &self,
        files: Vec<sigmaos_dpkg::DebFile>,
        compression: sigmaos_dpkg::Compression,
    ) -> Result<Vec<u8>, sigmaos_dpkg::BuildError> {
        sigmaos_dpkg::build_deb(&sigmaos_dpkg::DebSpec {
            control: self.to_control_file(),
            files,
            compression,
        })
    }
}

/// DPKG command generator for Debian package state inspections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DpkgQuery {
    pub package: String,
}

impl DpkgQuery {
    pub fn new(package: &str) -> Self {
        Self {
            package: package.to_string(),
        }
    }

    /// Command to inspect detailed package installation status.
    pub fn status_command(&self) -> String {
        format!("dpkg -s {}", self.package)
    }

    /// Command to list all installed packages on Debian substrate.
    pub fn list_command() -> String {
        "dpkg -l".to_string()
    }

    /// APT installation command for this package.
    pub fn install_command(&self) -> String {
        format!("apt-get install -y {}", self.package)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deb_priority_display() {
        // Arrange & Act & Assert
        assert_eq!(DebPriority::Required.to_string(), "required");
        assert_eq!(DebPriority::Optional.to_string(), "optional");
    }

    #[test]
    fn test_deb_section_display() {
        // Arrange & Act & Assert
        assert_eq!(DebSection::Devel.to_string(), "devel");
        assert_eq!(DebSection::Web.to_string(), "web");
    }

    #[test]
    fn test_depends_line() {
        // Arrange
        let ctrl = DebControl::new(
            "sigma-core",
            "1.0.0",
            "amd64",
            "SigmaOS Core Team <core@sigmaos.org>",
            "Core userspace libraries",
            DebPriority::Standard,
            DebSection::Libs,
            vec!["libc6 (>= 2.31)".into(), "libssl3".into()],
        );
        // Act
        let dep = ctrl.depends_line();
        // Assert
        assert_eq!(dep, "libc6 (>= 2.31), libssl3");
    }

    #[test]
    fn test_to_control_file() {
        // Arrange
        let ctrl = DebControl::new(
            "sigmaos-desktop",
            "0.1.0",
            "amd64",
            "SigmaOS Desktop Team <desktop@sigmaos.org>",
            "SigmaOS-inspired desktop environment",
            DebPriority::Optional,
            DebSection::Utils,
            vec!["wayland".into()],
        );
        // Act
        let file_content = ctrl.to_control_file();
        // Assert
        assert!(file_content.contains("Package: sigmaos-desktop"));
        assert!(file_content.contains("Priority: optional"));
        assert!(file_content.contains("Section: utils"));
        assert!(file_content.contains("Depends: wayland"));
    }

    #[test]
    fn test_control_no_depends() {
        // Arrange
        let ctrl = DebControl::new(
            "meta-pkg",
            "0.0.1",
            "all",
            "SigmaOS <info@sigmaos.org>",
            "Pure metadata package",
            DebPriority::Optional,
            DebSection::Admin,
            Vec::new(),
        );
        // Act
        let file_content = ctrl.to_control_file();
        // Assert
        assert!(!file_content.contains("Depends:"));
    }

    #[test]
    fn test_dpkg_status_command() {
        // Arrange
        let q = DpkgQuery::new("systemd");
        // Act & Assert
        assert_eq!(q.status_command(), "dpkg -s systemd");
    }

    #[test]
    fn test_dpkg_install_command() {
        // Arrange
        let q = DpkgQuery::new("neovim");
        // Act & Assert
        assert_eq!(q.install_command(), "apt-get install -y neovim");
    }

    #[test]
    fn test_to_deb_roundtrip() {
        // Arrange
        let ctrl = DebControl::new(
            "sigmaos-hello",
            "0.1.0-1",
            "amd64",
            "SigmaOS <info@sigmaos.org>",
            "Test package",
            DebPriority::Optional,
            DebSection::Utils,
            vec!["libc6 (>= 2.34)".into()],
        );
        let files =
            vec![
                sigmaos_dpkg::DebFile::new("usr/bin/sigmaos-hello", b"#!/bin/sh\n".to_vec())
                    .mode(0o755),
            ];
        // Act
        let deb = ctrl.to_deb(files, sigmaos_dpkg::Compression::Gz).unwrap();
        let parsed = sigmaos_dpkg::read_control(&deb).unwrap();
        // Assert
        assert_eq!(parsed.package().unwrap(), "sigmaos-hello");
        assert_eq!(parsed.version().unwrap().to_string(), "0.1.0-1");
        assert_eq!(parsed.get("Depends"), Some("libc6 (>= 2.34)"));
    }
}
