//! Planning and starting a game session.
//!
//! The SmartSteamEmu loader is a Windows executable, therefore it has to be run
//! through a Windows compatibility layer.  Proton is preferred because it
//! ships a modern Wine build with DXVK, but plain Wine works as well.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::core::paths::home_dir;
use crate::core::proton::{RuntimeCandidate, RuntimeKind};
use crate::core::winpath::PathMapper;

/// The command line of a launch.
#[derive(Clone, Debug)]
pub struct LaunchPlan {
    /// The program that is started.
    pub command: String,
    /// The arguments that are passed before the executable (`runinprefix`).
    pub prefix_args: Vec<String>,
    /// The arguments of the executable itself.
    pub args: Vec<String>,
    /// The environment of the process.
    pub env: BTreeMap<String, String>,
    /// The mapper that converts the Linux paths for this runtime.
    pub mapper: PathMapper,
    /// A human readable representation for the log panel.
    pub description: String,
    /// The directory the process is started in.
    pub working_dir: Option<PathBuf>,
}

impl LaunchPlan {
    /// The complete command line.
    pub fn command_line(&self) -> String {
        let mut parts = vec![quote_arg(&self.command)];
        parts.extend(self.prefix_args.iter().map(|arg| quote_arg(arg)));
        parts.extend(self.args.iter().map(|arg| quote_arg(arg)));
        parts.join(" ")
    }
}

/// Quotes an argument when it contains a space or a quote.
pub fn quote_arg(value: &str) -> String {
    if value.contains(' ') || value.contains('"') || value.contains('\'') {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_string()
    }
}

/// The default Proton compatibility data directory.
pub fn default_compat_data_path() -> PathBuf {
    home_dir().join(".local/share/Steam/steamapps/compatdata/sse-linux")
}

/// The default Wine prefix.
pub fn default_wine_prefix() -> PathBuf {
    match std::env::var_os("WINEPREFIX") {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => home_dir().join(".wine"),
    }
}

/// Chooses the runtime that should be used for a launch.
pub fn pick_runtime<'a>(
    candidates: &'a [RuntimeCandidate],
    settings: &crate::core::persist::RuntimeSettings,
) -> Option<&'a RuntimeCandidate> {
    if settings.kind == "custom" && !settings.custom_command.trim().is_empty() {
        return None;
    }

    if settings.kind == "proton" {
        if let Some(path) = &settings.proton_path {
            if let Some(explicit) = candidates.iter().find(|candidate| {
                candidate.kind == RuntimeKind::Proton && candidate.path == Path::new(path)
            }) {
                return Some(explicit);
            }
        }
        return candidates
            .iter()
            .find(|candidate| candidate.kind == RuntimeKind::Proton);
    }

    if settings.kind == "wine" {
        if let Some(path) = &settings.wine_path {
            if let Some(explicit) = candidates.iter().find(|candidate| {
                candidate.kind == RuntimeKind::Wine && candidate.path == Path::new(path)
            }) {
                return Some(explicit);
            }
        }
        return candidates
            .iter()
            .find(|candidate| candidate.kind == RuntimeKind::Wine);
    }

    // Automatic: Proton first (the best game compatibility), Wine as a fallback.
    candidates
        .iter()
        .find(|candidate| candidate.kind == RuntimeKind::Proton)
        .or_else(|| {
            candidates
                .iter()
                .find(|candidate| candidate.kind == RuntimeKind::Wine)
        })
}

/// The options of a launch.
#[derive(Clone, Debug)]
pub struct LaunchPlanOptions<'a> {
    /// The runtime that executes the loader.
    pub runtime: &'a RuntimeCandidate,
    /// The runtime settings of the user.
    pub settings: &'a crate::core::persist::RuntimeSettings,
    /// The Windows executable that is started.
    pub windows_exe: String,
    /// Additional arguments of the executable.
    pub args: Vec<String>,
    /// The root of the Steam installation.
    pub steam_root: Option<PathBuf>,
    /// The Proton compatibility data directory.
    pub compat_data_path: Option<PathBuf>,
    /// The directory the process is started in.
    pub working_dir: Option<PathBuf>,
}

/// Builds the command line that starts a Windows executable.
pub fn build_launch_plan(options: &LaunchPlanOptions) -> LaunchPlan {
    let LaunchPlanOptions {
        runtime,
        settings,
        windows_exe,
        args,
        steam_root,
        compat_data_path,
        working_dir,
    } = options;

    let mut env: BTreeMap<String, String> = settings.env.clone();

    if !settings.wine_dll_overrides.trim().is_empty() {
        env.insert(
            "WINEDLLOVERRIDES".into(),
            settings.wine_dll_overrides.trim().to_string(),
        );
    }

    if runtime.kind == RuntimeKind::Custom {
        let template = settings.custom_command.trim();
        let command = template.replace("{exe}", &quote_arg(windows_exe)).replace(
            "{args}",
            &args
                .iter()
                .map(|arg| quote_arg(arg))
                .collect::<Vec<_>>()
                .join(" "),
        );
        let mut parts = command.split_whitespace();
        let binary = parts.next().unwrap_or("").to_string();
        let rest: Vec<String> = parts.map(|part| part.to_string()).collect();
        return LaunchPlan {
            command: binary,
            prefix_args: Vec::new(),
            args: rest,
            env,
            mapper: PathMapper::new(None),
            description: command,
            working_dir: working_dir.clone(),
        };
    }

    if runtime.kind == RuntimeKind::Proton {
        let compat = compat_data_path
            .clone()
            .unwrap_or_else(default_compat_data_path);
        env.insert(
            "STEAM_COMPAT_DATA_PATH".into(),
            compat.display().to_string(),
        );
        env.insert(
            "STEAM_COMPAT_CLIENT_INSTALL_PATH".into(),
            steam_root
                .clone()
                .unwrap_or_else(home_dir)
                .display()
                .to_string(),
        );
        env.insert(
            "WINEPREFIX".into(),
            compat.join("pfx").display().to_string(),
        );
        // `runinprefix` starts the executable directly inside the Proton prefix
        // instead of going through the emulated Steam client.
        let mut plan_args = vec![windows_exe.clone()];
        plan_args.extend(args.iter().cloned());
        return LaunchPlan {
            command: runtime.path.display().to_string(),
            prefix_args: vec!["runinprefix".into()],
            args: plan_args,
            env,
            mapper: PathMapper::new(Some(compat.join("pfx/drive_c"))),
            description: format!("{} · runinprefix {windows_exe}", runtime.label),
            working_dir: working_dir.clone(),
        };
    }

    let prefix = settings
        .wine_prefix
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(default_wine_prefix);
    env.insert("WINEPREFIX".into(), prefix.display().to_string());
    let mut plan_args = vec![windows_exe.clone()];
    plan_args.extend(args.iter().cloned());
    LaunchPlan {
        command: runtime.path.display().to_string(),
        prefix_args: Vec::new(),
        args: plan_args,
        env,
        mapper: PathMapper::new(Some(prefix.join("drive_c"))),
        description: format!("{} · {windows_exe}", runtime.label),
        working_dir: working_dir.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::persist::RuntimeSettings;
    use crate::core::proton::{RuntimeCandidate, RuntimeSource};

    fn proton(path: &str) -> RuntimeCandidate {
        RuntimeCandidate {
            id: format!("proton:{path}"),
            kind: RuntimeKind::Proton,
            label: "Proton 9.0".into(),
            path: PathBuf::from(path),
            base_dir: PathBuf::from(path).parent().unwrap().to_path_buf(),
            version: "9.0".into(),
            source: RuntimeSource::System,
            detail: path.into(),
            usable: true,
        }
    }

    #[test]
    fn picks_proton_before_wine() {
        let candidates = vec![proton("/usr/bin/proton")];
        let settings = RuntimeSettings::default();
        let picked = pick_runtime(&candidates, &settings).unwrap();
        assert_eq!(picked.kind, RuntimeKind::Proton);
    }

    #[test]
    fn uses_the_selected_proton_build() {
        let candidates = vec![
            proton("/usr/share/steam/compatibilitytools.d/proton-cachyos-slr/proton"),
            proton("/opt/Proton-9.0/proton"),
        ];
        let settings = RuntimeSettings {
            kind: "proton".into(),
            proton_path: Some("/opt/Proton-9.0/proton".into()),
            ..Default::default()
        };
        let picked = pick_runtime(&candidates, &settings).unwrap();
        assert_eq!(picked.path, PathBuf::from("/opt/Proton-9.0/proton"));
    }

    #[test]
    fn builds_a_proton_command_line() {
        let runtime = proton("/usr/share/steam/compatibilitytools.d/proton-cachyos-slr/proton");
        let settings = RuntimeSettings {
            wine_dll_overrides: "winemenubuilder.exe=d".into(),
            ..Default::default()
        };
        let plan = build_launch_plan(&LaunchPlanOptions {
            runtime: &runtime,
            settings: &settings,
            windows_exe: "Z:\\home\\user\\loader.exe".into(),
            args: vec!["Z:\\home\\user\\launcher.ini".into()],
            steam_root: Some(PathBuf::from("/usr/share/steam")),
            compat_data_path: Some(PathBuf::from("/tmp/compat")),
            working_dir: None,
        });

        assert_eq!(plan.command, runtime.path.display().to_string());
        assert_eq!(plan.prefix_args, vec!["runinprefix".to_string()]);
        assert_eq!(plan.args[0], "Z:\\home\\user\\loader.exe");
        assert_eq!(plan.args[1], "Z:\\home\\user\\launcher.ini");
        assert_eq!(
            plan.env.get("WINEPREFIX").map(String::as_str),
            Some("/tmp/compat/pfx")
        );
        assert_eq!(
            plan.env
                .get("STEAM_COMPAT_CLIENT_INSTALL_PATH")
                .map(String::as_str),
            Some("/usr/share/steam")
        );
        assert_eq!(
            plan.env.get("WINEDLLOVERRIDES").map(String::as_str),
            Some("winemenubuilder.exe=d")
        );
        assert!(plan.command_line().contains("runinprefix"));
    }

    #[test]
    fn maps_the_prefix_to_the_c_drive() {
        let runtime = proton("/usr/bin/proton");
        let settings = RuntimeSettings::default();
        let plan = build_launch_plan(&LaunchPlanOptions {
            runtime: &runtime,
            settings: &settings,
            windows_exe: "Z:\\tmp\\x.exe".into(),
            args: Vec::new(),
            steam_root: None,
            compat_data_path: Some(PathBuf::from("/tmp/compat")),
            working_dir: None,
        });
        assert_eq!(
            plan.mapper.to_windows("/tmp/compat/pfx/drive_c/games"),
            "C:\\games"
        );
    }
}
