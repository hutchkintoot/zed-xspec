//! Checks java and a jar from the settings before the language server is started with them, so
//! that the error says what to change. The extension cannot see files outside its own folder,
//! which leaves running them: `extension.toml` lists the two commands used here.

use zed_extension_api::process::{Command, Output};

const MIN_JAVA: u32 = 21;
const HOW_TO_SET_JAVA: &str =
    "set lsp.xspec-ls.settings.java in Zed's settings to the java binary of Java 21 or newer";

/// Checks that `java` runs and is new enough. `source` is where its path came from.
pub fn java(java: &str, source: &str, env: &[(String, String)]) -> Result<(), String> {
    match run(java, &["-version"], env) {
        Some(result) => java_result(java, source, result),
        None => Ok(()),
    }
}

/// Checks that `java` can start the jar in `lsp.xspec-ls.settings.jar`.
pub fn jar(java: &str, jar: &str, env: &[(String, String)]) -> Result<(), String> {
    match run(java, &["-jar", jar, "--version"], env) {
        Some(Ok(output)) => jar_result(jar, &output),
        _ => Ok(()),
    }
}

/// `None` if Zed does not let the extension run it (`granted_extension_capabilities`): the
/// server may well start, so it is not checked.
fn run(java: &str, args: &[&str], env: &[(String, String)]) -> Option<Result<Output, String>> {
    let result = Command::new(java)
        .args(args.iter().copied())
        .envs(env.iter().cloned())
        .output();
    match result {
        Err(e) if e.contains("capability for process:exec") => None,
        result => Some(result),
    }
}

fn java_result(java: &str, source: &str, result: Result<Output, String>) -> Result<(), String> {
    let output = result.map_err(|e| {
        format!("Java could not be started from {source}: {java} ({e}). Correct it, or {HOW_TO_SET_JAVA}.")
    })?;
    if output.status != Some(0) {
        let why = first_line(&output);
        return Err(format!(
            "Java from {source} does not work: {java} ({why}). Correct it, or {HOW_TO_SET_JAVA}."
        ));
    }
    match major_version(&String::from_utf8_lossy(&output.stderr)) {
        Some(version) if version < MIN_JAVA => Err(format!(
            "The XSpec language server needs Java {MIN_JAVA} or newer, but {source} gives Java {version}: {java}. \
             Install a newer Java if needed, and {HOW_TO_SET_JAVA}."
        )),
        // An unknown version is not a reason to stop: java itself refuses a jar it cannot run.
        _ => Ok(()),
    }
}

fn jar_result(jar: &str, output: &Output) -> Result<(), String> {
    if output.status == Some(0) {
        return Ok(());
    }
    let why = first_line(output);
    Err(format!(
        "The jar in lsp.xspec-ls.settings.jar could not be started: {jar} ({why}). Set it to an \
         xspec-tools-VERSION-all.jar, or remove the setting to have the jar downloaded."
    ))
}

/// The major version in the output of `java -version`: 21 for `openjdk version "21.0.4"`, 8 for
/// `java version "1.8.0_292"`.
fn major_version(output: &str) -> Option<u32> {
    let (_, version) = output.split_once(" version \"")?;
    let mut numbers = version
        .split(|c: char| !c.is_ascii_digit())
        .map(|n| n.parse().ok());
    match numbers.next()?? {
        1 => numbers.next()?,
        major => Some(major),
    }
}

/// The first line that says something about the problem.
fn first_line(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("Picked up "))
        .map(|l| l.trim_start_matches("Error: ").to_string())
        .unwrap_or_else(|| match output.status {
            Some(code) => format!("exit code {code}"),
            None => "it was stopped".to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(status: i32, stderr: &str) -> Output {
        Output {
            status: Some(status),
            stdout: Vec::new(),
            stderr: stderr.into(),
        }
    }

    #[test]
    fn versions() {
        for (text, version) in [
            (
                "openjdk version \"27.0.1.1\" 2026-11-17\nOpenJDK Runtime",
                Some(27),
            ),
            ("openjdk version \"21\" 2023-09-19", Some(21)),
            ("openjdk version \"22-ea\" 2024-03-19", Some(22)),
            ("java version \"1.8.0_292\"", Some(8)),
            (
                "Picked up JAVA_TOOL_OPTIONS: -Dx=1\nopenjdk version \"17.0.9\"",
                Some(17),
            ),
            ("something else", None),
            ("", None),
        ] {
            assert_eq!(major_version(text), version, "{text}");
        }
    }

    #[test]
    fn old_java_names_its_source_and_version() {
        let old = Ok(output(0, "openjdk version \"17.0.9\" 2023-10-17"));
        let e = java_result("/jdk17/bin/java", "JAVA_HOME", old).unwrap_err();
        assert!(
            e.contains("JAVA_HOME gives Java 17: /jdk17/bin/java"),
            "{e}"
        );
        assert!(e.contains("lsp.xspec-ls.settings.java"), "{e}");
    }

    #[test]
    fn new_or_unknown_java_is_accepted() {
        for text in ["openjdk version \"21.0.4\"", "openjdk version \"27\"", "?"] {
            assert_eq!(java_result("java", "PATH", Ok(output(0, text))), Ok(()));
        }
    }

    #[test]
    fn missing_or_broken_java() {
        let missing = Err("No such file or directory (os error 2)".to_string());
        let e = java_result("/no/java", "JAVA_HOME", missing).unwrap_err();
        assert!(e.contains("from JAVA_HOME: /no/java (No such file"), "{e}");
        let e = java_result("/bin/false", "JAVA_HOME", Ok(output(1, ""))).unwrap_err();
        assert!(e.contains("/bin/false (exit code 1)"), "{e}");
    }

    #[test]
    fn jar_that_does_not_start() {
        assert_eq!(jar_result("a.jar", &output(0, "")), Ok(()));
        let text =
            "Picked up JAVA_TOOL_OPTIONS: -Dx=1\nError: Unable to access jarfile /no/a.jar\n";
        let e = jar_result("/no/a.jar", &output(1, text)).unwrap_err();
        assert!(
            e.contains("/no/a.jar (Unable to access jarfile /no/a.jar)"),
            "{e}"
        );
    }
}
