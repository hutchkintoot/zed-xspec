//! Zed extension for XSpec. The work is done by xspec-tools, the XSpec language server from
//! <https://github.com/hutchkintoot/xspec-tools>: `java -jar xspec-tools.jar lsp`. The jar is
//! downloaded from the latest release unless `lsp.xspec-ls.settings.jar` points at one. The run
//! tasks use the `xspec-runner` command. Its launcher, which the user installs, runs the XSpec
//! runner's command-line zip that is downloaded and unpacked here.

mod check;
mod options;

use std::fs;

use zed_extension_api::{
    self as zed, DownloadedFileType, GithubReleaseOptions, LanguageServerId,
    LanguageServerInstallationStatus, Worktree, serde_json, settings::LspSettings,
};

const SERVER_ID: &str = "xspec-ls";
const SERVER_REPO: &str = "hutchkintoot/xspec-tools";
/// Downloaded jars are stored as `xspec-tools-VERSION.jar` in the extension's working folder.
const JAR_PREFIX: &str = "xspec-tools-";
const RUNNER_REPO: &str = "hutchkintoot/xspec-runner";
/// The runner's zip is unpacked in `xspec-runner-VERSION/`, itself holding a folder of that name.
/// The runner's launcher looks for these folders: keep the names in step with it.
const RUNNER_PREFIX: &str = "xspec-runner-";
/// The name while unpacking, which the launcher does not look for.
const UNPACKING_PREFIX: &str = "unpacking-";

#[derive(Default)]
struct XSpecExtension {
    /// The downloaded jar, once found or fetched in this session.
    cached_jar: Option<String>,
    /// Whether the runner was looked for in this session, found or not.
    runner_checked: bool,
}

/// The command line that starts the jar: java, its options, and the jar.
struct Launch {
    java: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

impl XSpecExtension {
    /// Reads `lsp.xspec-ls.settings` (`java`, `jar`, `jvm_args`).
    fn launch(&mut self, worktree: &Worktree, id: &LanguageServerId) -> Result<Launch, String> {
        let settings = LspSettings::for_worktree(SERVER_ID, worktree).ok();
        let custom = settings.as_ref().and_then(|s| s.settings.clone());
        let get = |key: &str| -> Option<String> {
            custom
                .as_ref()
                .and_then(|v| v.get(key))
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        let env: Vec<(String, String)> = worktree.shell_env();
        let home = env
            .iter()
            .find(|(k, _)| k == "HOME")
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let expand = |p: String| -> String {
            if let Some(rest) = p.strip_prefix("~/") {
                format!("{home}/{rest}")
            } else {
                p
            }
        };

        let (java, source) = settings
            .as_ref()
            .and_then(|s| s.binary.as_ref())
            .and_then(|b| b.path.clone())
            .map(|p| (expand(p), "lsp.xspec-ls.binary.path"))
            .or_else(|| get("java").map(|p| (expand(p), "lsp.xspec-ls.settings.java")))
            .or_else(|| {
                env.iter()
                    .find(|(k, _)| k == "JAVA_HOME")
                    .map(|(_, v)| (format!("{v}/bin/java"), "JAVA_HOME"))
            })
            .or_else(|| worktree.which("java").map(|p| (p, "the PATH")))
            .ok_or_else(|| {
                "Java 21 or newer was not found. Install it, or set lsp.xspec-ls.settings.java to the java binary."
                    .to_string()
            })?;
        check::java(&java, source, &env)?;
        let jar = match get("jar") {
            Some(j) => {
                let jar = in_project(expand(j), &worktree.root_path());
                check::jar(&java, &jar, &env)?;
                jar
            }
            None => self.server_jar(id)?,
        };

        let mut args: Vec<String> = custom
            .as_ref()
            .and_then(|v| v.get("jvm_args"))
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_else(|| vec!["-Xss8m".into(), "-XX:+UseSerialGC".into()]);
        args.push("-jar".into());
        args.push(jar);
        Ok(Launch { java, args, env })
    }

    /// The jar from the latest release, downloaded once per version. Offline, the newest jar
    /// downloaded earlier is used.
    fn server_jar(&mut self, id: &LanguageServerId) -> Result<String, String> {
        if let Some(jar) = &self.cached_jar
            && fs::metadata(jar).is_ok_and(|m| m.is_file())
        {
            return Ok(jar.clone());
        }
        let status = |s: LanguageServerInstallationStatus| {
            zed::set_language_server_installation_status(id, &s)
        };
        status(LanguageServerInstallationStatus::CheckingForUpdate);
        let jar = match Self::download_latest(&status) {
            Ok(jar) => jar,
            Err(e) => match downloaded(JAR_PREFIX, ".jar").pop() {
                Some(jar) => jar,
                None => {
                    let msg = format!(
                        "could not download xspec-tools from github.com/{SERVER_REPO}: {e}. \
                         Set lsp.xspec-ls.settings.jar to a local xspec-tools jar instead."
                    );
                    status(LanguageServerInstallationStatus::Failed(msg.clone()));
                    return Err(msg);
                }
            },
        };
        status(LanguageServerInstallationStatus::None);
        // An absolute path: java runs in the project folder, not in the extension's.
        let abs = std::env::current_dir()
            .map_err(|e| format!("extension folder: {e}"))?
            .join(&jar)
            .to_string_lossy()
            .into_owned();
        self.cached_jar = Some(abs.clone());
        Ok(abs)
    }

    fn download_latest(
        status: &dyn Fn(LanguageServerInstallationStatus),
    ) -> Result<String, String> {
        let release = zed::latest_github_release(
            SERVER_REPO,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let version = release.version.trim_start_matches('v');
        let asset_name = format!("xspec-tools-{version}-all.jar");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("release {} has no {asset_name}", release.version))?;
        let jar = format!("{JAR_PREFIX}{version}.jar");
        if !fs::metadata(&jar).is_ok_and(|m| m.is_file()) {
            status(LanguageServerInstallationStatus::Downloading);
            zed::download_file(&asset.download_url, &jar, DownloadedFileType::Uncompressed)
                .map_err(|e| format!("downloading {asset_name}: {e}"))?;
            for old in downloaded(JAR_PREFIX, ".jar") {
                if old != jar {
                    fs::remove_file(&old).ok();
                }
            }
        }
        Ok(jar)
    }

    /// Downloads the latest XSpec runner for the run tasks, once per session. The language server
    /// does not need it, so a failure is only logged: the version downloaded earlier stays.
    fn update_runner(&mut self, id: &LanguageServerId) {
        if self.runner_checked {
            return;
        }
        self.runner_checked = true;
        let status = |s: LanguageServerInstallationStatus| {
            zed::set_language_server_installation_status(id, &s)
        };
        if let Err(e) = Self::download_runner(&status) {
            eprintln!("could not update the XSpec runner from github.com/{RUNNER_REPO}: {e}");
        }
        status(LanguageServerInstallationStatus::None);
    }

    fn download_runner(status: &dyn Fn(LanguageServerInstallationStatus)) -> Result<(), String> {
        let release = zed::latest_github_release(
            RUNNER_REPO,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let version = release.version.trim_start_matches('v');
        let folder = format!("{RUNNER_PREFIX}{version}");
        if fs::metadata(&folder).is_ok_and(|m| m.is_dir()) {
            return Ok(());
        }
        let asset_name = format!("{folder}.zip");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("release {} has no {asset_name}", release.version))?;
        status(LanguageServerInstallationStatus::Downloading);
        // Unpacked under another name first, so that a run never gets half a runner.
        let unpacking = format!("{UNPACKING_PREFIX}{folder}");
        fs::remove_dir_all(&unpacking).ok();
        zed::download_file(&asset.download_url, &unpacking, DownloadedFileType::Zip)
            .map_err(|e| format!("downloading {asset_name}: {e}"))?;
        fs::rename(&unpacking, &folder).map_err(|e| format!("renaming {unpacking}: {e}"))?;
        for old in downloaded(RUNNER_PREFIX, "") {
            if old != folder {
                fs::remove_dir_all(&old).ok();
            }
        }
        Ok(())
    }
}

/// The options for the server, from the user's and the project's settings.
fn server_options(worktree: &Worktree) -> serde_json::Value {
    let (settings, initialization_options) = LspSettings::for_worktree(SERVER_ID, worktree)
        .map(|s| (s.settings, s.initialization_options))
        .unwrap_or_default();
    options::for_server(settings, initialization_options)
}

/// The server runs in the project folder, so that is what a relative path starts from. The check
/// runs elsewhere and needs it in full.
fn in_project(path: String, root: &str) -> String {
    let absolute = path.starts_with(['/', '\\']) || path.get(1..2) == Some(":");
    if absolute {
        path
    } else {
        format!("{root}/{path}")
    }
}

/// What was downloaded earlier as `PREFIX VERSION SUFFIX`, oldest version first.
fn downloaded(prefix: &str, suffix: &str) -> Vec<String> {
    let mut found: Vec<(Vec<u64>, String)> = fs::read_dir(".")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|name| {
            let version = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
            let key = version
                .split(['.', '-'])
                .map(|p| p.parse().unwrap_or(0))
                .collect();
            Some((key, name))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

impl zed::Extension for XSpecExtension {
    fn new() -> Self {
        XSpecExtension::default()
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command, String> {
        let mut l = self.launch(worktree, id)?;
        self.update_runner(id);
        l.args.push("lsp".into());
        Ok(zed::Command {
            command: l.java,
            args: l.args,
            env: l.env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>, String> {
        Ok(Some(server_options(worktree)))
    }

    /// The same options as at initialization, on purpose: Zed sends them again with
    /// `workspace/didChangeConfiguration` when the user changes the settings, and xspec-tools
    /// applies them there too, without a restart. A change of `java`, `jar` or `jvm_args`, which
    /// only this extension reads, does need one.
    fn language_server_workspace_configuration(
        &mut self,
        _id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<serde_json::Value>, String> {
        Ok(Some(server_options(worktree)))
    }
}

zed::register_extension!(XSpecExtension);

#[cfg(test)]
mod tests {
    use super::in_project;

    #[test]
    fn relative_jars_are_in_the_project() {
        assert_eq!(in_project("lib/a.jar".into(), "/p"), "/p/lib/a.jar");
        assert_eq!(in_project("/lib/a.jar".into(), "/p"), "/lib/a.jar");
        assert_eq!(in_project("C:\\a.jar".into(), "/p"), "C:\\a.jar");
    }
}
