---
name: run-in-zed
description: Test this XSpec extension in the real Zed editor on the Hyprland desktop - open examples/ in a new Zed window, then check highlighting, outline, hover, go to definition, diagnostics and the run tasks with keystrokes (wtype) and screenshots (grim). Use when asked to run, try, test or screenshot the extension in Zed.
---

# Test the extension in Zed

This runs in the user's own desktop session (Hyprland, Wayland), in the Zed
they already have open. It opens a **new** window and sends keys only to that
window: `zed.sh` focuses it and checks that it took focus before every
keystroke. Tell the user before you start that you will take focus and type into
a Zed window.

`zed.sh` (next to this file) does the window work. Keep its state and the
screenshots in the scratchpad:

```bash
Z=.claude/skills/run-in-zed/zed.sh
export ZED_STATE=$SCRATCH/zed-window      # SCRATCH = the session scratchpad
```

Read each screenshot after you take it. A blank or wrong frame is a failure.

## 1. Check the install

The extension is installed as a dev extension: Zed links
`~/.local/share/zed/extensions/installed/xspec` to this repo and builds
`extension.wasm` and `grammars/xml.wasm` here.

```bash
ls -l ~/.local/share/zed/extensions/installed/xspec    # -> this repo
ls -l --time-style=full-iso extension.wasm src/lib.rs  # wasm newer than the source?
ls ~/.local/share/zed/extensions/work/xspec/           # downloaded xspec-tools-*.jar
xspec-runner --version                                 # the run tasks need it, 0.10.0 or later
```

If the link is missing, or `src/lib.rs`, `extension.toml` or `languages/` changed
after the wasm was built, Zed has to rebuild it. Ask the user to run **zed:
install dev extension** on the repo, or **zed: rebuild dev extension** (from the
Extensions page). This can't be done from the command line.

## 2. Open the examples

```bash
$Z open examples examples/src/test/xspec/prices.xspec   # prints the address and geometry
sleep 8                                                 # let the language server start
$Z shot $SCRATCH/open.png
```

Open `examples/` as its own folder: the run tasks use the worktree root as the
project folder. `prices.xspec` has a failure on purpose (line 19).

Expect: **XSpec** in the status bar, XML highlighting, ▷ markers next to
`x:description` and each `x:scenario`. If `examples/target/xspec-reports` exists,
expect a wavy underline on line 19's `x:expect` too.

## 3. Drive it

Zed's Linux keys, through `zed.sh keys`
(`-M mod` holds a modifier, `-m mod` lets it go, `-k Name` sends a named key):

| What | Keys |
|---|---|
| Go to line:column | `$Z keys -M ctrl g -m ctrl` then `$Z type 7:30` then `$Z keys -k Return` |
| Outline | `$Z keys -M ctrl -M shift o -m shift -m ctrl` |
| Hover | `$Z keys -M ctrl k -m ctrl -M ctrl i -m ctrl` |
| Go to definition | `$Z keys -k F12` |
| Open a file / switch tab | `$Z keys -M ctrl p -m ctrl`, `$Z type prices.xspec`, `$Z keys -k Return` |
| Command palette | `$Z keys -M ctrl -M shift p -m shift -m ctrl` then `$Z type …` |
| Close a popup | `$Z keys -k Escape` |

Wait 0.5 to 1 s between steps, and about 2 s before you take a screenshot of hover
or completion results.

Things to check in `prices.xspec`:

- **Outline**: the nested scenarios and `x:expect`s, listed by label.
- **Hover** at 7:30 (`p:with-vat`): the signature, "The price with VAT added,
  rounded to cents." and `prices.xsl:7`.
- **Go to definition** at 7:30: opens `src/main/xsl/prices.xsl` at the
  `xsl:function`.
- **Run a scenario**: go to 13:10 and run **editor: spawn nearest task** from the
  command palette. Wait about 20 s. The terminal should show `Tests run: 5,
  Failures: 1, Errors: 0, Skipped: 4` and exit code 1. Zed shows the command as
  `bash -i -c 'xspec-runner'` without its arguments. That is only how Zed
  displays it: the 4 skipped tests show that `--scenario-at` was passed.
- **Failure line**: it scrolls off the top of the terminal. Check it in a shell:
  `cd examples && xspec-runner --scenario-at src/test/xspec/prices.xspec:13 | grep failed`
  should print `src/test/xspec/prices.xspec:19:7: failed: …`.

`order.xspec` (Schematron) and `strings.xspec` (XQuery) cover the other kinds of
tests.

## 4. Read the log

```bash
grep -E 'xspec|ERROR' ~/.local/share/zed/logs/Zed.log | tail -30
```

The `[lsp] starting language server process … xspec-tools-….jar lsp` line shows
which java and jar were used. These lines are not this extension's fault:
`[relatedFiles] unknown language xspec` (another language server; it says the
same for xslt), `failed to resize alacritty pty`, and the ollama, lmstudio and
llama.cpp connection errors.

## 5. Clean up

Running tasks writes `examples/target/` (gitignored). Close the window with
`$Z close` only if the user doesn't want to look at it. Leaving it open is fine.

## Pitfalls

- Hyprland 0.57 with a Lua config rejects `hyprctl dispatch focuswindow …` and
  wants `hyprctl dispatch 'hl.dsp.focus({ window = "address:…" })'`. `zed.sh`
  tries the Lua form first and falls back to the old one. If focus fails, check
  `hyprctl dispatch` by hand before you suspect Zed.

- `ctrl-alt--` (go back) did nothing here. Switch files with `ctrl-p` instead.
- The window may be floating at a small size. Screenshots follow its current
  geometry, so they still work.
- Don't use `--user-data-dir` for a separate Zed: it starts without the dev
  extension, and installing one needs the UI.
