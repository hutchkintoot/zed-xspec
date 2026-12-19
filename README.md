# XSpec for Zed

Write and run [XSpec](https://github.com/xspec/xspec) tests for XSLT, XQuery and Schematron in [Zed](https://zed.dev).

This extension adds the XSpec language to Zed (`.xspec` files), with highlighting, an outline, a language server and run tasks. The work is done by **xspec-tools**, the language server and runner from [xspec-runner-maven-plugin](https://github.com/hutchkintoot/xspec-runner-maven-plugin#editors), which runs the same code as the Maven plugin and the `xspec-runner` command. The extension downloads it from that project's latest release.

The [manual](docs/manual.md) walks through every feature with the sample project in [`examples/`](examples).

## Requirements

- **Java 21 or newer.** The extension looks at the `java` setting, then `JAVA_HOME`, then `java` on the `PATH`.
- **For the run tasks**, the small `xspec-runner` launcher on the `PATH` (see [Running tests](#running-tests)). The language server doesn't need it.

## Install

Until it's in Zed's extension registry, install it as a dev extension. You need Rust installed with rustup, which Zed uses to compile dev extensions, and Zed must be restarted after installing Rust so it finds `cargo`.

1. Clone this repository.
2. In Zed, run **zed: install dev extension** from the command palette and choose the clone.

The language server needs a release of xspec-runner-maven-plugin with `xspec-tools-VERSION-all.jar` (0.10.0 or later). Before that, or offline on first use, build the jar (`./mvnw -pl lsp -am package -DskipTests` in that project, on Java 21) and point the `jar` setting at it.

## Settings

All optional, in Zed's `settings.json`:

```json
"lsp": {
  "xspec-ls": {
    "settings": {
      "java": "/usr/lib/jvm/java-21-openjdk/bin/java",
      "jar": "~/.local/share/xspec-tools/xspec-tools.jar",
      "jvm_args": ["-Xss8m", "-Xmx1g"]
    },
    "initialization_options": {
      "validateDelayMs": 300,
      "loadExtensions": false,
      "reportsDirectories": []
    }
  }
}
```

- **`jar`** uses a local xspec-tools jar instead of downloading one.
- **`jvm_args`** replaces the default JVM options, `-Xss8m -XX:+UseSerialGC`.
- **`validateDelayMs`** is how long the language server waits after a change before validating against XSpec's schema.
- **`loadExtensions`** lets the language server run the project's Saxon initializer when it compiles the tests, so tests of stylesheets that call Java extension functions compile. It is off by default because that runs the project's own code as soon as you open one of its XSpec files: turn it on only for projects you trust. The initializer and its class path are read from `.zed/xslt.json`, as the [XSLT extension](https://github.com/hutchkintoot/zed-xslt) does.
- **`reportsDirectories`** lists more reports folders to read run results from, when the runner writes them elsewhere than `target/xspec-reports` (its `-o` option, or the plugin's `reportsDirectory`).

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
- **XSpec: run all tests** (from **task: spawn**): runs every test in `src/test/xspec`, with the Maven plugin's defaults, as `mvn verify` does. For tests in another folder, add a task that names it (`"args": ["tests"]`).

Each failed expectation is printed as `path:line:col: failed: …`, which Zed's terminal links to the `x:expect`. When a run ends, the language server also shows its failures in the editor, on their `x:expect`. It reads them from the JUnit reports in `target/xspec-reports/junit`, so runs of `mvn verify` show up the same way.

These tasks run the `xspec-runner` command, so one of these must be on the `PATH`, at version 0.10.0 or later (`xspec-runner --version` tells). Install one only:

- **The launcher**, a small script that runs the jar the extension downloaded, so it follows the extension's updates:

  ```sh
  curl -fsSL -o /tmp/xspec-runner https://github.com/hutchkintoot/xspec-runner-maven-plugin/releases/latest/download/xspec-runner
  chmod +x /tmp/xspec-runner
  mv /tmp/xspec-runner ~/.local/bin/xspec-runner
  ```

  `~/.local/bin` must be on the `PATH`. The `mv` replaces an older `xspec-runner` there, including a link to a command-line install, without changing what the link pointed to. The launcher works once the extension has downloaded the jar, which happens the first time Zed opens an XSpec file. `XSPEC_TOOLS_JAR` points it at another jar.
- **Or the [command-line zip](https://github.com/hutchkintoot/xspec-runner-maven-plugin#command-line)**, if you use the runner outside Zed too: unzip it and put its `bin` folder on the `PATH` (or link `bin/xspec-runner` into `~/.local/bin`). It provides `xspec-runner` itself and needs no launcher. With a version older than 0.10.0, running a file works, but running a single scenario fails, and failures are not printed as links.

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

## Licence

MIT
