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

The extension downloads the latest xspec-tools release once per Zed session and
keeps it until Zed quits. **editor: restart language server** reuses the same jar.
To pick up a new release, quit Zed with **zed: quit** from the command palette
(there is no restart command), start it again with `zeditor`, and check the jar in
the `[lsp] starting language server process` line of the log. Zed restores its
windows and unsaved changes, but not always every window: tell the user what you
did. Restarting closes every Zed window, so do it only when the user asks.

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
| Completion | `$Z keys -M ctrl -k space -m ctrl` |
| Undo | `$Z keys -M ctrl z -m ctrl` |
| Reload the file from disk | command palette, `editor: reload file` |
| Close a popup | `$Z keys -k Escape` |

**Every plain argument to `wtype` is typed as text.** Name keys with `-k`:
`-M ctrl space -m ctrl` types ctrl+s, ctrl+p, ctrl+a, ctrl+c and ctrl+e, and the
ctrl+s **saves the file**. Single letters (`-M ctrl g`) are fine.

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

### Completion

Completion needs edits. Autosave is off, so don't save them, and put the file
back when you're done (see below). In `prices.xspec`:

- **Functions in `x:call/@function`**: go to 7:27 (just after `p:`), press
  Delete 8 times to remove `with-vat`, then ctrl+space. Expect `p:format` and
  `p:with-vat` with their signatures, and a doc panel with the comment and
  `prices.xsl:14`. Press Down and Return to choose `p:with-vat`, which puts
  the line back.
- **Elements**: go to 10:16 (the end of `</x:call>`), press Return, and type `<`.
  The list opens without ctrl+space: `x:call`, `x:context`, `x:expect`, … with
  each element's documentation and attributes beside it.
- **Attributes**: type `x:expect` and press Return. That inserts
  `<x:expect label=""` with the cursor inside the quotes. Type `a`, press Escape
  and End, then type a space. The menu opens by itself with the 8 other
  attributes (`as`, `expand-text`, `href`, `pending`, `port`, `result-type`,
  `select`, `test`), without `label`, which is already there. This tag has no `>`
  yet: before xspec-tools 0.10.1 the menu stayed empty here until a letter was
  typed (xslt-tools#13).

The grey one-line preview above the menu (with "Alt") is Zed's AI edit
prediction, not the language server.

**Put the file back**: undo (25 × ctrl+z covers the steps above), then check
`git status --short examples/`. If a file was saved by mistake, run
`git checkout -- FILE` and then **editor: reload file**, so the buffer matches
the disk and the tab shows no dot.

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

Running tasks writes `examples/target/` (gitignored). `git status` should show nothing else. Close the window with
`$Z close` only if the user doesn't want to look at it. Leaving it open is fine.

## 6. Capture the LSP traffic

When Zed shows something the server doesn't seem to say, record what Zed sends
and what the server answers. Zed's own **dev: open language server logs** has the
RPC view behind a dropdown that keys can't reach, and opening it once left the
window not redrawing at all. Use a logging `java` instead: both extensions read
`lsp.<server>.settings.java` per project, so a temporary `.zed/settings.json` in the
opened folder changes only that project, not the user's settings.

1. Write the wrapper in the scratchpad:

   ```bash
   L=$SCRATCH/lsplog; mkdir -p $L; : > $L/in.log; : > $L/out.log
   cat > $L/java-tee.sh <<EOF
   #!/bin/bash
   tee -a $L/in.log | /usr/bin/java "\$@" | tee -a $L/out.log
   EOF
   chmod +x $L/java-tee.sh
   ```

2. Point the project at it. The server is `xspec-ls`, or `xslt-ls` for the XSLT
   extension. **If the folder already has a `.zed/settings.json`, stop and ask the
   user**: don't overwrite or merge into it.

   ```bash
   P=examples/.zed/settings.json; [ -e $P ] && echo "exists: ask first"
   mkdir -p examples/.zed
   printf '{ "lsp": { "xspec-ls": { "settings": { "java": "%s" } } } }\n' $L/java-tee.sh > $P
   ```

3. Zed doesn't restart a running server when settings change. Close the test
   window and open a new one (`$Z close`, `$Z open …`). Check the log line
   `starting language server process. binary path: ".../java-tee.sh"`.
4. Note where the logs end, do the steps, then decode only what came after:

   ```bash
   wc -c < $L/in.log > $L/in.mark; wc -c < $L/out.log > $L/out.mark
   # … the steps …
   python3 -I .claude/skills/run-in-zed/lsp-decode.py $L --line 8
   ```

   It prints each `didChange` (with line 8 of the text: the servers get the whole
   text each time), each request with a position, and the answers:

   ```
   didChange v4: line 8 = '                  <xsl:output method="text" i'
   textDocument/completion id 7 at line 8, character 29, context {'triggerKind': 1}
   answer to 7 (textDocument/completion): 19: ['xsl:import', 'xsl:include', …]
   ```

   `--all` adds every other message.
5. Clean up: delete the `settings.json` you wrote, close the window, and check
   `git status` in that repo. The wrapper and logs stay in the scratchpad.

To ask the server directly, without Zed, write a small LSP client in the
scratchpad: start `java -jar JAR lsp` in the project folder, send `initialize`,
`initialized` and `didOpen`, then a `didChange` with the whole text and a request
at a position. That separates what the server answers from what Zed shows.

## Pitfalls

- Hyprland 0.57 with a Lua config rejects `hyprctl dispatch focuswindow …` and
  wants `hyprctl dispatch 'hl.dsp.focus({ window = "address:…" })'`. `zed.sh`
  tries the Lua form first and falls back to the old one. If focus fails, check
  `hyprctl dispatch` by hand before you suspect Zed.

- `ctrl-alt--` (go back) did nothing here. Switch files with `ctrl-p` instead.
- The window may be floating at a small size. Screenshots follow its current
  geometry, so they still work. Focusing a floating window leaves it under other
  windows, and the screenshot then shows them: `zed.sh` brings it to the top
  each time it focuses it.
- Don't use `--user-data-dir` for a separate Zed: it starts without the dev
  extension, and installing one needs the UI.
