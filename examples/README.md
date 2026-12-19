# Sample project

A small project laid out like a Maven one, to try the extension with: open this folder in Zed.

- `src/main/xsl/prices.xsl`: two functions, a template rule and a named template.
- `src/test/xspec/prices.xspec`: their tests. **One fails on purpose** (`rounds to cents`), to show a failure in
  the terminal and in the editor.
- `src/main/xquery/strings.xqm` and `src/test/xspec/strings.xspec`: an XQuery library module and its tests.
- `src/main/schematron/order.sch` and `src/test/xspec/order.xspec`: a Schematron schema and its tests.

Reports go to `target/xspec-reports/`, as with the Maven plugin. See [the manual](../docs/manual.md).
