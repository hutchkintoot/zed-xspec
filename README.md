# XSpec for Zed

Write and run [XSpec](https://github.com/xspec/xspec) tests for XSLT, XQuery and Schematron in [Zed](https://zed.dev).

This extension adds the XSpec language to Zed (`.xspec` files), with highlighting, an outline, a language server and run tasks. The language server is **[xspec-tools](https://github.com/hutchkintoot/xspec-tools)**, which checks tests with the same code as the [XSpec runner](https://github.com/hutchkintoot/xspec-runner)'s Maven plugin and `xspec-runner` command. The extension downloads it from xspec-tools' latest release, and the runner that the run tasks use from its own.

The [manual](docs/manual.md) walks through every feature with screenshots, using the sample project in [`examples/`](examples).

## Requirements

- **Java 21 or newer.** The extension looks at the `java` setting, then `JAVA_HOME`, then `java` on the `PATH`. If the one it finds is too old or doesn't start, Zed's status bar says that the server failed; click the message to see which Java it was and what to change.
- **For the run tasks**, the `xspec-runner` launcher on the `PATH`, installed once (see [Running tests](#running-tests)). The language server doesn't need it.

## Install

In Zed, open the Extensions page (**zed: extensions** in the command palette), search for **XSpec** and install it. To work on the extension itself, see [Development](#development).

The language server is downloaded from [xspec-tools' releases](https://github.com/hutchkintoot/xspec-tools/releases) the first time Zed opens an XSpec file. Offline on first use, build the jar (`./mvnw package -DskipTests` in a clone of xspec-tools, on Java 21) and point the `jar` setting at it.

## Settings

All optional, in Zed's `settings.json`:

```json
"lsp": {
  "xspec-ls": {
    "settings": {
      "java": "/usr/lib/jvm/java-21-openjdk/bin/java",
      "jar": "~/.local/share/xspec-tools/xspec-tools.jar",
      "jvm_args": ["-Xss8m", "-Xmx1g"],
      "validateDelayMs": 300,
      "loadExtensions": false,
      "reportsDirectories": []
    }
  }
}
```

After changing `java`, `jar` or `jvm_args`, run **editor: restart language server** from an open `.xspec` file. It only restarts the servers of the file you are in, so it does nothing for XSpec from `settings.json`.

- **`jar`** uses a local xspec-tools jar (`xspec-tools-VERSION-all.jar`) instead of downloading one. A relative path starts from the project folder.
- **`jvm_args`** replaces the default JVM options, `-Xss8m -XX:+UseSerialGC`.
- **`validateDelayMs`** is how long the language server waits after a change before validating against XSpec's schema.
- **`loadExtensions`** lets the language server run the project's Saxon initializer when it compiles the tests, so tests of stylesheets that call Java extension functions compile. It is off by default because that runs the project's own code as soon as you open one of its XSpec files: turn it on only for projects you trust. The initializer and its class path are read from `.zed/xslt.json`, as the [XSLT extension](https://github.com/hutchkintoot/zed-xslt) does.
- **`reportsDirectories`** lists more reports folders to read run results from, when the runner writes them elsewhere than `target/xspec-reports` (its `-o` option, or the plugin's `reportsDirectory`).

A name that isn't one of these has no effect, and Zed shows a message about it when the language server starts or the settings change. Until 0.3.0, `validateDelayMs`, `loadExtensions` and `reportsDirectories` had to be under `initialization_options` instead of `settings`. That still works; if an option is in both, the one in `settings` counts.

## Editing

- **Diagnostics.** XSpec's own RELAX NG schema checks the file as you type. When you open or save it, XSpec compiles the tests and Saxon compiles the result, so errors in the stylesheet or query under test show too, on the attribute that names it (`stylesheet`, `query-at`, `schematron`), with a link to the place.
- **Completion and hover** for XSpec's elements and attributes, and for the functions, named templates and modes of the stylesheet under test (and of `x:helper` stylesheets) in `x:call/@function`, `x:call/@template` and `x:context/@mode`, with their signatures and documentation comments.
- **Go to definition** from `stylesheet`, `schematron`, `query-at` and `href` to the file, from a function, template or mode name to its declaration, and from `x:like` to the shared scenario.
- **Outline** of the scenarios and expectations, by label.

Includes, imports and `href`s are followed through the project's XML catalogs: `catalogs` in `.zed/xslt.json`, else `XML_CATALOG_FILES`.

## Running tests

The ▶ in the gutter (or **task: spawn**) offers:

- **XSpec: run FILE**, next to `x:description`: runs the file's tests.
- **XSpec: run the scenario at FILE:LINE**, next to each `x:scenario`: runs that scenario only. The file's other scenarios are reported as pending.
- **XSpec: run all tests** (from **task: spawn**): runs every test in the project's test folder, in `src/test/xspec`, or else in the whole project.
- **XSpec: set up this project** (from **task: spawn**, with an XSpec file open): see [Setting up a project](#setting-up-a-project).

Each failed expectation is printed as `path:line:col: failed: …`, which Zed's terminal links to the `x:expect`. When a run ends, the language server also shows its failures in the editor, on their `x:expect`. It reads them from the JUnit reports in `target/xspec-reports/junit`, so runs of `mvn verify` show up the same way.

### Setting up a project

A project with its tests in `src/test/xspec`, and no XML catalogs or Java extensions, needs no setup. For another one, open one of its XSpec files and run **XSpec: set up this project** from **task: spawn**. It looks for the test folder, the catalogs and the Saxon initializers, in the `pom.xml` that runs the tests if there is one, shows what it found, and writes it to `.zed/xslt.json` when you agree:

```json
{
  "xspec": { "tests": "xspec" },
  "catalogs": ["catalog.xml"]
}
```

The run tasks and the language server both read that file, so they resolve the same catalogs. The [runner's README](https://github.com/hutchkintoot/xspec-runner#project-file) describes the format. This needs xspec-runner 0.13.0 or later.

### Installing the launcher

These tasks run the `xspec-runner` command. The extension downloads the [XSpec runner](https://github.com/hutchkintoot/xspec-runner#command-line) and keeps it up to date, but an extension can't put a command on the `PATH`. On Linux and macOS, install its launcher once:

```sh
mkdir -p ~/.local/bin
rm -f ~/.local/bin/xspec-runner
curl -fsSL -o ~/.local/bin/xspec-runner https://github.com/hutchkintoot/xspec-runner/releases/latest/download/xspec-runner
chmod +x ~/.local/bin/xspec-runner
xspec-runner --version
```

- `~/.local/bin` must be on the `PATH`. If the command is missing, the task's terminal reports that `xspec-runner` was not found.
- The runner is downloaded the first time Zed opens an XSpec file, and updated when Zed has been restarted. The launcher runs the highest version it finds, also among zips you unpacked in `~/.local/share/xspec-runner/`.
- **If you already have an `xspec-runner`**, from the command-line zip or the launcher that extension 0.1.0 suggested, the commands above replace it. The `rm` matters: if it is a link, `curl` would overwrite the file it points to.
- **On Windows**, there is no launcher: download `xspec-runner-VERSION.zip` from the [latest release](https://github.com/hutchkintoot/xspec-runner/releases/latest), unzip it and put its `bin` folder on the `PATH`.

The tasks run in the worktree's root, which the runner takes as the project folder. To run with other options (coverage, catalogs, an initializer), add a task of your own to `.zed/tasks.json`, for example:

```json
[
  {
    "label": "XSpec: all tests with coverage",
    "command": "xspec-runner",
    "args": ["--coverage", "--catalog", "catalog.xml"],
    "cwd": "$ZED_WORKTREE_ROOT"
  }
]
```

`xspec-runner --help` lists every option.

## Development

To try a change, install the extension from a clone as a dev extension. You need Rust installed with rustup, which Zed uses to compile dev extensions, and Zed must be restarted after installing Rust so it finds `cargo`.

1. Uninstall XSpec from the Extensions page if it is installed from the registry.
2. Clone this repository.
3. In Zed, run **zed: install dev extension** from the command palette and choose the clone.

After changing the extension, use **Rebuild** on it in Zed's Extensions page. To work on the language server at the same time, build xspec-tools and point the `jar` setting at it; after changing the jar, run **editor: restart language server**.

```sh
cargo fmt --check
cargo clippy --release --target wasm32-wasip2 -- -D warnings
cargo test
cargo build --release --target wasm32-wasip2    # check that the extension compiles
```

CI (`.github/workflows/ci.yml`) runs the same on pushes to `main` and on pull requests.

The extension declares the `xml` grammar at the same revision as Zed's XML extension and the XSLT extension. When the XML extension moves to a new revision, update `extension.toml` here too.

## License

MIT, see [LICENSE](LICENSE).
