# Security

## Reporting a problem

Do not report a security problem as a public issue. Report it privately through GitHub's
private vulnerability reporting for this repository:
<https://github.com/tpt-solutions/tpt-civil/security/advisories/new>

Include the version or commit, the steps to reproduce, and what you expect to happen. You will get
an acknowledgement; the maintainer will say what happens next.

*Owner to confirm:* private vulnerability reporting must be switched on in the repository settings
(Settings > Security > Private vulnerability reporting). Until it is, use the maintainer contact in
the repository profile.

## What is in scope

- The command line tools, the web page and its server, the MCP server, and the WebAssembly build.
- Input handling: a malformed input file, request or project file that crashes, hangs or reads or
  writes outside what it should.
- The web server is for `127.0.0.1` by default and has no login. Exposing it on a network is a
  deployment decision, and the README says so.

## What is not

- The numbers. Concept-level estimates are not a design basis. A wrong rate or a wrong standard is a
  data correction; open a "Data correction" issue (see the issue templates).
