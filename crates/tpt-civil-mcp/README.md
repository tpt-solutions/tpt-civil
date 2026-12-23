# tpt-civil-mcp

`civil-mcp` is a Model Context Protocol server over stdio. It lets an AI assistant list the
tpt-civil models, read their inputs, run them, and diff two runs. It calls the same route table
as the web page, so the results match the page and the CLI.

Build and run:

    cargo build -p tpt-civil-mcp --release
    target/release/civil-mcp        # reads JSON-RPC lines on stdin, writes replies on stdout

Register it with an MCP client, for example in a `.mcp.json`:

    { "mcpServers": { "tpt-civil": { "command": "C:/path/to/target/release/civil-mcp.exe" } } }

Tools: `list_apps`, `get_inputs`, `list_examples`, `run_app`, `diff_reports`. Inputs that are not
given take the reference values; values outside the ranges are rejected with a message that names
the field. Results are concept-level estimates and carry their "Not checked" lists.
