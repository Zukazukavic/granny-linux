//! The state of the application.
//!
//! The store owns the configuration (`config.xml`, shared with the Windows
//! launcher), the Linux specific settings and the launch pipeline that turns a
//! game entry into a running SmartSteamEmu session.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Instant;

use crate::core::defaults::{
    as_flag, as_number, as_text, default_game_entry, default_global_config, game_list,
    normalise_game_entry, normalise_global_config, set_game_list, ConfigValue, GameEntry,
    GlobalConfig,
};
use crate::core::ini::{build_launcher_ini, encode_utf16};
use crate::core::launch::{build_launch_plan, default_compat_data_path, pick_runtime, LaunchPlan};
use crate::core::paths::{
    ensure_dir, ensure_writable_sse_folder, home_dir, locate_payload, resolve_app_paths, AppPaths,
    PayloadSource, PayloadStatus,
};
use crate::core::persist::{load_settings, save_settings, AppSettings};
use crate::core::proton::{detect_runtimes, prepare_compat_prefix, RuntimeCandidate, RuntimeKind};
use crate::core::steam::{scan_steam, SteamLibrary};
use crate::core::winpath::PathMapper;
use crate::core::xml::{parse_config, serialise_config};

/// The maximum number of log lines that are kept in memory.
const MAX_LOG_LINES: usize = 2000;

/// An event of a running launch.
#[derive(Clone, Debug)]
pub enum LaunchEvent {
    /// A line of the output of the runtime.
    Output {
        /// The number of the launch the line belongs to.
        launch: u64,
        /// The line itself.
        line: String,
    },
}

/// A game that is currently running.
struct RunningLaunch {
    /// The number of the launch.
    id: u64,
    /// The process of the runtime.
    child: Child,
    /// The command line that was used.
    description: String,
    /// The moment the game was started.
    started: Instant,
}

/// The result of a launch.
#[derive(Clone, Debug, Default)]
pub struct LaunchResult {
    /// Whether the game was started.
    pub ok: bool,
    /// A message for the user interface.
    pub message: String,
    /// The command line that was used.
    pub command: String,
}

/// The state of the application.
pub struct AppStore {
    /// The directories the launcher works with.
    pub paths: AppPaths,
    config: GlobalConfig,
    settings: AppSettings,
    payload: PayloadStatus,
    steam: Option<SteamLibrary>,
    runtimes: Vec<RuntimeCandidate>,
    log_lines: Vec<String>,
    running: Vec<RunningLaunch>,
    bundled_folder: Option<PathBuf>,
    events_tx: Sender<LaunchEvent>,
    events_rx: Receiver<LaunchEvent>,
    next_launch_id: u64,
}

impl AppStore {
    /// Creates a store that uses the default directories.
    pub fn new(bundled_folder: Option<PathBuf>) -> Self {
        Self::with_paths(resolve_app_paths(), bundled_folder)
    }

    /// Creates a store with explicit directories (used by the tests).
    pub fn with_paths(paths: AppPaths, bundled_folder: Option<PathBuf>) -> Self {
        let (events_tx, events_rx) = mpsc::channel();
        Self {
            paths,
            config: default_global_config(),
            settings: AppSettings::default(),
            payload: PayloadStatus {
                source: PayloadSource::Missing,
                folder: PathBuf::new(),
                files: None,
                complete: false,
            },
            steam: None,
            runtimes: Vec::new(),
            log_lines: Vec::new(),
            running: Vec::new(),
            bundled_folder,
            events_tx,
            events_rx,
            next_launch_id: 1,
        }
    }

    /* ------------------------------------------------------------- lifecycle */

    /// Loads the configuration and refreshes the discovered state.
    pub fn init(&mut self) {
        let _ = ensure_dir(&self.paths.config_dir);
        let _ = ensure_dir(&self.paths.data_dir);
        let _ = ensure_dir(&self.paths.log_dir);

        self.settings = load_settings(&self.paths.settings_path);
        self.config = self.load_config();
        self.refresh_payload();
        self.refresh_runtimes();
        self.refresh_steam();
    }

    /// Reads the configuration from the disk.
    fn load_config(&self) -> GlobalConfig {
        let config_path = self
            .settings
            .config_path
            .clone()
            .unwrap_or_else(|| self.paths.config_path.display().to_string());
        match fs::read_to_string(&config_path) {
            Ok(raw) => normalise_global_config(parse_config(&raw)),
            Err(_) => default_global_config(),
        }
    }

    /// Reloads the payload, the runtimes and the Steam library.
    pub fn refresh(&mut self) {
        self.refresh_payload();
        self.refresh_runtimes();
        self.refresh_steam();
    }

    /// Locates the SmartSteamEmu binaries.
    fn refresh_payload(&mut self) {
        let user_folder = self.settings.sse_folder.as_ref().map(PathBuf::from);
        let lookup = locate_payload(user_folder.as_deref(), self.bundled_folder.as_deref());

        if lookup.complete && lookup.source == PayloadSource::Bundled {
            // The bundle is read-only – copy it to a writable location.
            if let Ok((folder, copied)) =
                ensure_writable_sse_folder(&self.paths, self.bundled_folder.as_deref())
            {
                self.payload = PayloadStatus {
                    source: PayloadSource::Bundled,
                    folder: folder.clone(),
                    files: Some(crate::core::paths::inspect_payload(&folder)),
                    complete: true,
                };
                let changed = copied
                    || self.settings.sse_folder.as_deref()
                        != Some(folder.to_str().unwrap_or_default());
                self.settings.sse_folder = Some(folder.display().to_string());
                if changed {
                    self.persist_settings();
                }
                return;
            }
        }

        self.payload = lookup;
    }

    /// Searches the system for the runtimes.
    fn refresh_runtimes(&mut self) {
        self.runtimes = detect_runtimes();
    }

    /// Scans the Steam libraries.
    fn refresh_steam(&mut self) {
        self.steam = scan_steam(None);
    }

    /* --------------------------------------------------------------- getters */

    /// The configuration of the launcher.
    pub fn config(&self) -> &GlobalConfig {
        &self.config
    }

    /// The Linux specific settings.
    pub fn settings(&self) -> &AppSettings {
        &self.settings
    }

    /// The state of the payload.
    pub fn payload(&self) -> &PayloadStatus {
        &self.payload
    }

    /// The discovered runtimes.
    pub fn runtimes(&self) -> &[RuntimeCandidate] {
        &self.runtimes
    }

    /// The scanned Steam library.
    pub fn steam(&self) -> Option<&SteamLibrary> {
        self.steam.as_ref()
    }

    /// The lines of the log panel.
    pub fn log_lines(&self) -> &[String] {
        &self.log_lines
    }

    /// The games of the library in the order in which they were added.
    ///
    /// The order is the one of the configuration file – the sorting of the
    /// library must not change it.
    fn raw_games(&self) -> Vec<GameEntry> {
        game_list(&self.config)
    }

    /// The games of the library, sorted and grouped like the Windows launcher.
    ///
    /// The upstream launcher sorts the list by the name or leaves it in the
    /// order in which the games were added and groups them by their type
    /// (Steam or not) or by their category.
    pub fn games(&self) -> Vec<GameEntry> {
        let mut games = game_list(&self.config);
        // `SortByDateAdded` keeps the order in which the games were added.
        if as_text(self.config.get("SortBy")) == "SortByName" {
            games.sort_by_key(|game| as_text(game.get("GameName")).to_lowercase());
        }
        if as_text(self.config.get("GroupBy")) == "GroupByType" {
            games.sort_by_key(|game| u8::from(as_number(game.get("AppId")) == 0));
        }
        if as_text(self.config.get("GroupBy")) == "GroupByCategory" {
            games.sort_by_key(|game| as_text(game.get("Category")).to_lowercase());
        }
        games
    }

    /// The path of the configuration file.
    pub fn config_path(&self) -> PathBuf {
        match &self.settings.config_path {
            Some(path) => PathBuf::from(path),
            None => self.paths.config_path.clone(),
        }
    }

    /* --------------------------------------------------------------- setters */

    /// Replaces the configuration and writes it to the disk.
    pub fn save_config(&mut self, config: GlobalConfig) {
        self.config = normalise_global_config(config);
        self.persist_config();
    }

    /// Adds or updates a game.
    pub fn upsert_game(&mut self, game: GameEntry) {
        let mut games = self.raw_games();
        let normalised = normalise_game_entry(game.clone());
        let name = as_text(normalised.get("GameName"));
        let app_id = as_number(normalised.get("AppId"));
        let index = games.iter().position(|entry| {
            as_text(entry.get("GameName")) == name && as_number(entry.get("AppId")) == app_id
        });
        match index {
            Some(index) => games[index] = normalised,
            None => games.push(normalised),
        }
        set_game_list(&mut self.config, games);
        self.persist_config();
    }

    /// Removes a game.
    pub fn remove_game(&mut self, game: &GameEntry) {
        let name = as_text(game.get("GameName"));
        let app_id = as_number(game.get("AppId"));
        let games: Vec<GameEntry> = self
            .raw_games()
            .into_iter()
            .filter(|entry| {
                !(as_text(entry.get("GameName")) == name && as_number(entry.get("AppId")) == app_id)
            })
            .collect();
        set_game_list(&mut self.config, games);
        self.persist_config();
    }

    /// Replaces the Linux specific settings and writes them to the disk.
    pub fn save_settings(&mut self, settings: AppSettings) {
        let previous_folder = self.settings.sse_folder.clone();
        let previous_selection = (
            self.settings.runtime.kind.clone(),
            self.settings.runtime.proton_path.clone(),
            self.settings.runtime.wine_path.clone(),
        );
        self.settings = settings;
        self.persist_settings();

        if previous_folder != self.settings.sse_folder {
            self.refresh_payload();
        }
        // Scanning the file system for Proton and Wine is expensive – only do
        // it when the selected runtime actually changed.
        let selection = (
            self.settings.runtime.kind.clone(),
            self.settings.runtime.proton_path.clone(),
            self.settings.runtime.wine_path.clone(),
        );
        if previous_selection != selection {
            self.refresh_runtimes();
        }
    }

    /// Writes the configuration to the disk.
    fn persist_config(&mut self) {
        let target = self.config_path();
        if let Some(parent) = target.parent() {
            let _ = ensure_dir(parent);
        }
        if let Err(error) = fs::write(&target, serialise_config(&self.config)) {
            self.log(format!("Could not write {}: {error}", target.display()));
        }
    }

    /// Writes the settings to the disk.
    fn persist_settings(&mut self) {
        if let Err(error) = save_settings(&self.paths.settings_path, &self.settings) {
            self.log(format!("Could not write the settings: {error}"));
        }
    }

    /* ---------------------------------------------------------------- launch */

    /// The mapper of the current runtime.
    pub fn current_mapper(&self) -> PathMapper {
        self.current_plan().mapper
    }

    /// The launch plan of the current runtime.
    fn current_plan(&self) -> LaunchPlan {
        let compat_data_path = self.compat_data_path();
        let steam_root = self.steam.as_ref().map(|steam| steam.steam_root.clone());

        let runtime = match pick_runtime(&self.runtimes, &self.settings.runtime) {
            Some(runtime) => runtime,
            None => {
                let mut plan = build_launch_plan(&crate::core::launch::LaunchPlanOptions {
                    runtime: &RuntimeCandidate {
                        id: "none".into(),
                        kind: RuntimeKind::Custom,
                        label: "none".into(),
                        path: PathBuf::new(),
                        base_dir: PathBuf::new(),
                        version: String::new(),
                        source: crate::core::proton::RuntimeSource::User,
                        detail: String::new(),
                        usable: false,
                    },
                    settings: &self.settings.runtime,
                    windows_exe: String::new(),
                    args: Vec::new(),
                    steam_root: steam_root.clone(),
                    compat_data_path: Some(compat_data_path),
                    working_dir: None,
                });
                plan.mapper = PathMapper::new(None);
                return plan;
            }
        };

        build_launch_plan(&crate::core::launch::LaunchPlanOptions {
            runtime,
            settings: &self.settings.runtime,
            windows_exe: String::new(),
            args: Vec::new(),
            steam_root,
            compat_data_path: Some(compat_data_path),
            working_dir: None,
        })
    }

    /// The directory that holds the compatibility data of Proton.
    pub fn compat_data_path(&self) -> PathBuf {
        self.settings
            .runtime
            .compat_data_path
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(default_compat_data_path)
    }

    /// Builds the `launcher.ini` of a game without starting it.
    pub fn preview_ini(&self, game: &GameEntry, extra_args: &str) -> String {
        let plan = self.current_plan();
        build_launcher_ini(
            game,
            &self.config,
            &self.payload.folder.display().to_string(),
            &|path: &str| plan.mapper.to_windows(path),
            extra_args,
        )
    }

    /// Starts a game through the SmartSteamEmu loader.
    pub fn launch(
        &mut self,
        game: &GameEntry,
        extra_args: &str,
        without_emu: bool,
    ) -> LaunchResult {
        if !self.payload.complete {
            return LaunchResult {
                ok: false,
                message: "The SmartSteamEmu binaries were not found. Point the launcher to your \
SmartSteamEmu folder in the runtime settings."
                    .into(),
                command: String::new(),
            };
        }

        let compat_data_path = self.compat_data_path();
        let steam_root = self.steam.as_ref().map(|steam| steam.steam_root.clone());

        let Some(runtime) = pick_runtime(&self.runtimes, &self.settings.runtime).cloned() else {
            return LaunchResult {
                ok: false,
                message: "No Wine or Proton runtime was found. Install Proton (Steam → Settings → \
Compatibility) or plain Wine and try again."
                    .into(),
                command: String::new(),
            };
        };

        let plan = build_launch_plan(&crate::core::launch::LaunchPlanOptions {
            runtime: &runtime,
            settings: &self.settings.runtime,
            windows_exe: String::new(),
            args: Vec::new(),
            steam_root,
            compat_data_path: Some(compat_data_path.clone()),
            working_dir: Some(self.payload.folder.clone()),
        });

        let loader = if as_flag(game.get("Use64Launcher")) {
            self.payload
                .files
                .as_ref()
                .map(|files| files.loader64.clone())
                .unwrap_or_default()
        } else {
            self.payload
                .files
                .as_ref()
                .map(|files| files.loader32.clone())
                .unwrap_or_default()
        };
        let loader_windows = plan.mapper.to_windows(&loader.display().to_string());

        if without_emu {
            let exe_windows = plan.mapper.to_windows(&as_text(game.get("Path")));
            let mut args = vec![exe_windows];
            if !extra_args.is_empty() {
                args.push(extra_args.to_string());
            }
            return self.spawn_process(
                &plan.command,
                &[plan.prefix_args.clone(), args].concat(),
                &plan.env,
                &plan.description,
                plan.working_dir.clone(),
            );
        }

        let ini_text = build_launcher_ini(
            game,
            &self.config,
            &self.payload.folder.display().to_string(),
            &|path: &str| plan.mapper.to_windows(path),
            extra_args,
        );

        // Proton refuses to start when the compatibility data path is missing.
        if runtime.kind == RuntimeKind::Proton {
            if let Err(error) = fs::create_dir_all(&compat_data_path) {
                return LaunchResult {
                    ok: false,
                    message: format!("Could not create the Proton prefix directory: {error}"),
                    command: String::new(),
                };
            }
            // `runinprefix` does not prepare the prefix – the drives of the
            // prefix have to exist before the loader is started.
            if let Err(error) = prepare_compat_prefix(&compat_data_path) {
                self.log(format!("Could not prepare the Proton prefix: {error}"));
            }
        }

        let ini_path = self.payload.folder.join("launcher.ini");
        if let Err(error) = fs::write(&ini_path, encode_utf16(&ini_text)) {
            return LaunchResult {
                ok: false,
                message: format!("Could not write launcher.ini: {error}"),
                command: String::new(),
            };
        }

        // The Windows launcher empties the log before a run when configured to
        // do so.
        if as_flag(self.config.get("CleanLog")) && as_flag(self.config.get("EnableLog")) {
            let log_file = self.payload.folder.join("SmartSteamEmu.log");
            if log_file.is_file() {
                let _ = fs::write(&log_file, "");
            }
        }

        self.log(format!("launcher.ini written to {}", ini_path.display()));
        self.log(ini_text.replace("\r\n", "\n"));

        let ini_windows = plan.mapper.to_windows(&ini_path.display().to_string());
        let mut args = plan.prefix_args.clone();
        args.push(loader_windows);
        args.push(ini_windows);
        self.spawn_process(
            &plan.command,
            &args,
            &plan.env,
            &plan.description,
            plan.working_dir.clone(),
        )
    }

    /// Starts a process and watches its output.
    ///
    /// The output of the runtime is not written to the terminal of the
    /// launcher – it is read by a thread and shown in the log of the
    /// interface, which is the only place where the user can see it.
    fn spawn_process(
        &mut self,
        command: &str,
        args: &[String],
        env: &BTreeMap<String, String>,
        description: &str,
        working_dir: Option<PathBuf>,
    ) -> LaunchResult {
        if command.is_empty() {
            return LaunchResult {
                ok: false,
                message: "No runtime was selected.".into(),
                command: description.to_string(),
            };
        }

        let mut process = Command::new(command);
        process
            .args(args)
            .envs(env)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = working_dir {
            if dir.is_dir() {
                process.current_dir(dir);
            }
        }

        match process.spawn() {
            Ok(mut child) => {
                let id = self.next_launch_id;
                self.next_launch_id += 1;

                if let Some(stdout) = child.stdout.take() {
                    self.read_output(id, stdout, "out");
                }
                if let Some(stderr) = child.stderr.take() {
                    self.read_output(id, stderr, "err");
                }

                self.log(format!("$ {description}"));
                self.running.push(RunningLaunch {
                    id,
                    child,
                    description: description.to_string(),
                    started: Instant::now(),
                });
                LaunchResult {
                    ok: true,
                    message: "The loader was started. The output of the runtime appears in the \
log."
                        .into(),
                    command: description.to_string(),
                }
            }
            Err(error) => LaunchResult {
                ok: false,
                message: format!("Could not start the game: {error}"),
                command: description.to_string(),
            },
        }
    }

    /// Reads the output of a runtime and forwards it into the log.
    fn read_output<R: std::io::Read + Send + 'static>(
        &self,
        id: u64,
        stream: R,
        origin: &str,
    ) {
        let sender = self.events_tx.clone();
        let origin = origin.to_string();
        std::thread::spawn(move || {
            let reader = BufReader::new(stream);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() {
                    continue;
                }
                if sender
                    .send(LaunchEvent::Output {
                        launch: id,
                        line: format!("[{origin}] {line}"),
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
    }

    /// Collects the output of the running games and notices the games that
    /// ended.
    ///
    /// The method is called by the timer of the interface, because the output
    /// of the runtime arrives in the background.
    pub fn poll(&mut self) {
        loop {
            match self.events_rx.try_recv() {
                Ok(LaunchEvent::Output { launch: _, line }) => {
                    self.log(line);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break,
            }
        }

        let mut finished: Vec<(u64, Option<i32>, String, u128)> = Vec::new();
        let mut problems: Vec<String> = Vec::new();
        for launch in self.running.iter_mut() {
            match launch.child.try_wait() {
                Ok(Some(status)) => finished.push((
                    launch.id,
                    status.code(),
                    launch.description.clone(),
                    launch.started.elapsed().as_millis(),
                )),
                Ok(None) => {}
                Err(error) => {
                    problems.push(format!("The game could not be watched: {error}"));
                    finished.push((
                        launch.id,
                        None,
                        launch.description.clone(),
                        launch.started.elapsed().as_millis(),
                    ));
                }
            }
        }

        for problem in problems {
            self.log(problem);
        }

        if finished.is_empty() {
            return;
        }
        self.running
            .retain(|launch| !finished.iter().any(|(id, ..)| *id == launch.id));

        for (_id, code, description, millis) in finished {
            match code {
                Some(0) => self.log(format!(
                    "The game {description} ended after {millis} ms without an error."
                )),
                Some(code) => self.log(format!(
                    "The game {description} failed with the exit code {code} after {millis} ms."
                )),
                None => self.log(format!(
                    "The game {description} was stopped after {millis} ms."
                )),
            }
        }
    }

    /// Stops every running game.
    pub fn stop_all(&mut self) {
        for launch in &mut self.running {
            let _ = launch.child.kill();
        }
        self.running.clear();
    }

    /// The number of the running processes.
    pub fn running_count(&self) -> usize {
        self.running.len()
    }

    /* ------------------------------------------------------------------ logs */

    /// Appends a line to the log.
    pub fn log(&mut self, message: impl Into<String>) {
        let message = message.into();
        if message.is_empty() {
            return;
        }
        for line in message.split('\n') {
            if line.is_empty() {
                continue;
            }
            self.log_lines.push(line.to_string());
            self.append_to_log_file(line);
        }
        if self.log_lines.len() > MAX_LOG_LINES {
            let excess = self.log_lines.len() - MAX_LOG_LINES;
            self.log_lines.drain(0..excess);
        }
    }

    /// Writes a line into the log file of the launcher.
    ///
    /// The file makes it possible to read the output of a game after the
    /// launcher was closed.
    fn append_to_log_file(&self, line: &str) {
        use std::io::Write;
        let path = self.paths.log_dir.join("launcher.log");
        if let Ok(mut file) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{line}");
        }
    }

    /// Writes the log into a file of the log directory.
    ///
    /// The path of the file is returned, so that it can be shown to the user.
    pub fn save_log(&mut self) -> std::io::Result<PathBuf> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or_default();
        let path = self.paths.log_dir.join(format!("launcher-{stamp}.log"));
        let mut text = String::new();
        for line in &self.log_lines {
            text.push_str(line);
            text.push('\n');
        }
        fs::write(&path, text)?;
        Ok(path)
    }

    /// Removes every line of the log.
    pub fn clear_log(&mut self) {
        self.log_lines.clear();
    }

    /// The directory of the logs.
    pub fn log_dir(&self) -> &Path {
        &self.paths.log_dir
    }

    /// The home directory of the user.
    pub fn home(&self) -> PathBuf {
        home_dir()
    }
}

/// Creates an empty game entry.
pub fn empty_game() -> GameEntry {
    let mut game = default_game_entry();
    game.insert("GameName".into(), ConfigValue::Text(String::new()));
    game
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store() -> (AppStore, PathBuf) {
        let base = std::env::temp_dir().join(format!(
            "sse-store-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ));
        let config_dir = base.join("config");
        let data_dir = base.join("data");
        let paths = AppPaths {
            config_dir: config_dir.clone(),
            data_dir: data_dir.clone(),
            sse_folder: data_dir.join("SmartSteamEmu"),
            config_path: config_dir.join("config.xml"),
            settings_path: config_dir.join("settings.json"),
            log_dir: data_dir.join("logs"),
        };
        let mut store = AppStore::with_paths(paths, None);
        store.init();
        (store, base)
    }

    #[test]
    fn adds_and_removes_games() {
        let (mut store, base) = temp_store();
        let mut game = empty_game();
        game.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        game.insert("AppId".into(), ConfigValue::Number(620));

        store.upsert_game(game.clone());
        assert_eq!(store.games().len(), 1);
        assert!(store.config_path().is_file());

        store.remove_game(&game);
        assert!(store.games().is_empty());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn persists_the_configuration() {
        let (mut store, base) = temp_store();
        let mut game = empty_game();
        game.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        game.insert("AppId".into(), ConfigValue::Number(620));
        store.upsert_game(game);

        let written = fs::read_to_string(store.config_path()).unwrap();
        assert!(written.contains("<GameName>Portal 2</GameName>"));

        let mut other = AppStore::with_paths(store.paths.clone(), None);
        other.init();
        assert_eq!(other.games().len(), 1);
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn sorts_and_groups_the_library() {
        let (mut store, base) = temp_store();

        let mut portal = empty_game();
        portal.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        portal.insert("AppId".into(), ConfigValue::Number(620));
        portal.insert("Category".into(), ConfigValue::Text("Shooter".into()));

        let mut notepad = empty_game();
        notepad.insert("GameName".into(), ConfigValue::Text("Notepad".into()));
        notepad.insert("AppId".into(), ConfigValue::Number(0));

        store.upsert_game(portal);
        store.upsert_game(notepad);

        // `SortByName` sorts the library by the name of the games.
        let names: Vec<String> = store
            .games()
            .iter()
            .map(|game| as_text(game.get("GameName")))
            .collect();
        assert_eq!(names, vec!["Notepad", "Portal 2"]);

        // `GroupByType` moves the games without an AppID to the end.
        let mut config = store.config().clone();
        config.insert("SortBy".into(), ConfigValue::Text("SortByDateAdded".into()));
        config.insert("GroupBy".into(), ConfigValue::Text("GroupByType".into()));
        store.save_config(config);

        let names: Vec<String> = store
            .games()
            .iter()
            .map(|game| as_text(game.get("GameName")))
            .collect();
        assert_eq!(names, vec!["Portal 2", "Notepad"]);

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn builds_a_preview_of_the_ini() {
        let (store, base) = temp_store();
        let mut game = empty_game();
        game.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        game.insert(
            "Path".into(),
            ConfigValue::Text("/games/portal2.exe".into()),
        );
        let ini = store.preview_ini(&game, "");
        assert!(ini.contains("[Launcher]"));
        assert!(ini.contains("AppId = 0"));
        let _ = fs::remove_dir_all(&base);
    }
}
