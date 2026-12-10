//! Where the Discord client puts its IPC socket, per platform. Pure: no I/O.
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Macos,
    Linux,
    Windows,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Macos
        } else {
            Os::Linux
        }
    }
}

/// Directories where Discord can put its socket on Unix, in order of preference.
const UNIX_ENV_VARS: [&str; 4] = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"];
/// Subdirectories for Discord as Flatpak or Snap (Linux only).
const LINUX_SUBDIRS: [&str; 2] = ["app/com.discordapp.Discord", "snap.discord"];

/// All candidate paths for `discord-ipc-0` through `-9`: per directory, and 0..9 within a directory.
pub fn candidate_paths(env: impl Fn(&str) -> Option<String>, os: Os) -> Vec<PathBuf> {
    if os == Os::Windows {
        return (0..10).map(|i| PathBuf::from(format!(r"\\.\pipe\discord-ipc-{i}"))).collect();
    }
    let mut bases: Vec<String> = UNIX_ENV_VARS
        .iter()
        .filter_map(|k| env(k))
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .collect();
    bases.push("/tmp".to_string());

    let mut dirs: Vec<String> = Vec::new();
    for base in &bases {
        dirs.push(base.clone());
        if os == Os::Linux {
            dirs.extend(LINUX_SUBDIRS.iter().map(|s| format!("{base}/{s}")));
        }
    }

    let mut out: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        for i in 0..10 {
            let p = PathBuf::from(format!("{dir}/discord-ipc-{i}"));
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        let map: HashMap<&str, &str> = pairs.iter().copied().collect();
        move |k| map.get(k).map(|v| v.to_string())
    }

    fn strs(paths: Vec<PathBuf>) -> Vec<String> {
        paths.into_iter().map(|p| p.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn macos_tmpdir_with_and_without_trailing_slash() {
        for tmp in ["/var/folders/ab/T/", "/var/folders/ab/T"] {
            let got = strs(candidate_paths(env(&[("TMPDIR", tmp)]), Os::Macos));
            assert_eq!(got[0], "/var/folders/ab/T/discord-ipc-0");
            assert_eq!(got[9], "/var/folders/ab/T/discord-ipc-9");
            assert_eq!(got[10], "/tmp/discord-ipc-0", "/tmp is the last fallback");
            assert_eq!(got.len(), 20);
        }
    }

    #[test]
    fn order_within_a_dir_is_0_to_9() {
        let got = strs(candidate_paths(env(&[]), Os::Macos));
        let expect: Vec<String> = (0..10).map(|i| format!("/tmp/discord-ipc-{i}")).collect();
        assert_eq!(got, expect);
    }

    #[test]
    fn env_priority_on_unix() {
        let e = env(&[("XDG_RUNTIME_DIR", "/run/user/1000"), ("TMPDIR", "/a"), ("TMP", "/b"), ("TEMP", "/c")]);
        let got = strs(candidate_paths(e, Os::Macos));
        let firsts: Vec<&String> = got.iter().step_by(10).collect();
        assert_eq!(firsts, ["/run/user/1000/discord-ipc-0", "/a/discord-ipc-0", "/b/discord-ipc-0", "/c/discord-ipc-0", "/tmp/discord-ipc-0"]);
    }

    #[test]
    fn linux_includes_flatpak_and_snap_subdirs() {
        let got = strs(candidate_paths(env(&[("XDG_RUNTIME_DIR", "/run/user/1000")]), Os::Linux));
        for p in [
            "/run/user/1000/discord-ipc-0",
            "/run/user/1000/app/com.discordapp.Discord/discord-ipc-0",
            "/run/user/1000/snap.discord/discord-ipc-0",
            "/tmp/discord-ipc-0",
        ] {
            assert!(got.iter().any(|g| g == p), "ontbreekt: {p}");
        }
        // Plain directory before the subdirectories.
        let plain = got.iter().position(|g| g == "/run/user/1000/discord-ipc-0").unwrap();
        let flatpak = got.iter().position(|g| g == "/run/user/1000/app/com.discordapp.Discord/discord-ipc-0").unwrap();
        assert!(plain < flatpak);
    }

    #[test]
    fn macos_has_no_linux_subdirs() {
        let got = strs(candidate_paths(env(&[("TMPDIR", "/a")]), Os::Macos));
        assert!(!got.iter().any(|g| g.contains("snap.discord") || g.contains("com.discordapp")));
    }

    #[test]
    fn duplicates_and_empty_vars_are_skipped() {
        let e = env(&[("XDG_RUNTIME_DIR", "/tmp/"), ("TMPDIR", "/tmp"), ("TMP", ""), ("TEMP", "  ")]);
        let got = strs(candidate_paths(e, Os::Macos));
        assert_eq!(got.len(), 10, "only /tmp, once: {got:?}");
    }

    #[test]
    fn windows_uses_named_pipes_and_ignores_env() {
        let got = strs(candidate_paths(env(&[("TMPDIR", "/a")]), Os::Windows));
        let expect: Vec<String> = (0..10).map(|i| format!(r"\\.\pipe\discord-ipc-{i}")).collect();
        assert_eq!(got, expect);
    }
}
