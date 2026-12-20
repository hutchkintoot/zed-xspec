# Manual

A walk through the extension with the sample project in [`examples/`](../examples). Open that folder in Zed (**File → Open**), with the extension installed and `xspec-runner` on the `PATH` (see the [README](../README.md)).

## The sample project

It is laid out like a Maven project, so the runner's defaults find everything:

| File | What it is |
|---|---|
| `src/main/xsl/prices.xsl` | Two functions, a template rule and a named template |
| `src/test/xspec/prices.xspec` | Their tests; `rounds to cents` fails on purpose |
| `src/main/xquery/strings.xqm`, `src/test/xspec/strings.xspec` | An XQuery library module and its tests |
| `src/main/schematron/order.sch`, `src/test/xspec/order.xspec` | A Schematron schema and its tests |

## Opening an XSpec file

Open `src/test/xspec/prices.xspec`. The first time, the extension downloads xspec-tools (the status bar shows it), and the language server unpacks XSpec into `~/.cache/xspec-tools`. Then:

- **Highlighting**: XSpec's elements stand out from the XML they test; XPath attributes (`select`, `test`) are coloured apart from labels and plain values.
- **Outline** (**outline: toggle**, or the outline panel): the scenarios and expectations, nested, by label.

![prices.xspec open in Zed](images/editor.png)

![The outline of prices.xspec: scenarios and expectations by label](images/outline.png)

## Diagnostics while typing

In `<x:expect label="adds a quarter" select="125"/>`, change `label` to `ltabel`. XSpec's schema reports at once that the attribute is not allowed there, and lists the ones that are. Misspelt elements are reported the same way. Change it back.

![An attribute XSpec's schema does not allow, with the attributes it does](images/schema-diagnostic.png)

Now break the stylesheet under test: in `prices.xsl`, change `$price * (1 + $rate)` to `$price * (1 + $rat)` and save. Back in `prices.xspec`, save it (or reopen it): the `stylesheet` attribute is marked with `prices.xsl:10:…: Variable $rat has not been declared`, and the diagnostic links to the place. These come from compiling the tests, as a run would, without running them. Undo the change in `prices.xsl`.

![An error in the stylesheet under test, shown on the stylesheet attribute](images/stylesheet-diagnostic.png)

## Completion, hover and navigation

- In `<x:call function="p:with-vat">`, clear the value and ask for completion (**editor: show completions**): the functions of `prices.xsl` are offered with their signatures, and the comment written before each.

  ![Completing the functions of prices.xsl in x:call/@function](images/completion.png)

- Hover `p:with-vat`: its signature, the comment written before it, and where it is.

  ![Hover on p:with-vat](images/hover.png)

- **Go to definition** (F12) on `p:with-vat` or on `heading` (in `x:call template="heading"`) opens the declaration; on the `stylesheet` attribute, it opens `prices.xsl`.
- Type `<` inside a scenario: the XSpec elements allowed there are offered. In a start tag, the attributes not yet written are offered, with what they do.

  ![The XSpec elements allowed in a scenario, with the documentation of x:call](images/element-completion.png)

## Running tests

- Click ▶ next to `<x:description` (or use **task: spawn**) and choose **XSpec: run prices.xspec**.

  ![The XSpec tasks for prices.xspec](images/tasks.png)

  The terminal shows the run; the failing expectation is printed as

  ```
  src/test/xspec/prices.xspec:19:7: failed: VAT at 12 % on an odd price rounds to cents: Expected Result: 11.18
  ```

  Ctrl-click (Cmd-click on macOS) the path to jump to the `x:expect`.

  ![The run in Zed's terminal, with the failure and the summary](images/run.png)

- Once the run ends, the editor marks the same `x:expect` with the failure. It stays until a later run of the file passes. Hover it to see the message. Change `11.18` to `11.19` and run the file again: the mark goes away.

  ![The failed expectation marked in the editor after a run](images/failure.png)

- Click ▶ next to `<x:scenario label="at 25 %">` and choose **XSpec: run the scenario at …**: only that scenario runs; the others are reported as pending.
- **task: spawn** → **XSpec: run all tests** runs the three files, as `mvn verify` would with the Maven plugin.

Reports go to `target/xspec-reports/`: JUnit XML in `junit/`, and XSpec's HTML reports in `html/` (`html/index.html` is an overview).

## Results from Maven

The editor reads results from the JUnit reports, whatever wrote them. In a Maven project using [xspec-runner-maven-plugin](https://github.com/hutchkintoot/xspec-runner) 0.10.0 or later, `mvn verify` in a terminal marks the failures in the editor too.
