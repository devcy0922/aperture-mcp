# Aperture-MCP

Aperture-MCP is a secure proxy wrapper placed between an MCP client and an MCP server. It intercepts `tools/call` JSON-RPC requests, queries a policy gateway for risk scores, and blocks high-risk tool calls dynamically by returning JSON-RPC error payloads.

## Deployment

Aperture-MCP wraps stdio-based MCP servers. The proxy spawns the target MCP server as a child process and intercepts stdout/stdin line-by-line.

```
MCP Client ---> Aperture-MCP ---> Policy Gateway (/decide)
                    |
                    +---> Target MCP Server (Child Process)
```

## Usage

```bash
# Basic run wrapping a target server
aperture-mcp -- /path/to/target-mcp-server --arg1 value1
```

## Environment Variables

- `AEGIS_ROUTER_DECIDE_URL`: URL to query policy evaluations (Default: `http://localhost:15000/decide`).
- `AEGIS_BLOCK_ON_RISK`: If set to `true`, halts tool calls flagged with `approval_required=true` by returning a JSON-RPC error code `-32603`.
