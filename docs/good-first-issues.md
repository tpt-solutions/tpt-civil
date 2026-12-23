# Good first issues

Small tasks for a first contribution. Contributions are by issue only (see
[CONTRIBUTING.md](../CONTRIBUTING.md)): open an issue that says you want to take one, and the
maintainer will confirm it.

These are written as issue titles. Apply the label `good first issue` when the repository's labels
are set up (the owner does this; see TODO.md).

1. **Add a screenshot of the web page to the README.** Run the server, take one screenshot of a
   report with the "Not checked" panel visible, and add it under the Web page heading. Save it
   under `docs/images/`.
2. **Add a test for `civil profile status` on a single-app profile.** Use an app's generic profile
   and check the count line in the output.
3. **Name the wrong unit in one error message.** Find one message that gives a unit that does not
   match its value, fix it, and add a test that checks the message.
4. **Add a "did you mean" test for a nested key.** The hint works on top-level keys; add a case for
   a key inside a table (see `tpt_civil_cli::did_you_mean`).
5. **Write a recipe for the MCP tools.** Add one example of a prompt and the tool calls it makes
   to `docs/cookbook.md`, using only the five tools in `crates/tpt-civil-mcp`.
6. **Check a tutorial end to end.** Follow one of `docs/tutorials/`, note any step that does not
   match what happens, and open an issue with the output you saw.
7. **Add the Australian region's first placeholder file.** Run `civil init-region --region AU`
   and check the file it writes loads. Do not enter values; that needs sources.
