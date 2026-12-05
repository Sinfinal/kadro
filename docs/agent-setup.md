# Kadro Agent Setup Runbook

Paste this into Claude Code, Codex, Cursor, OpenCode, Gemini CLI, or Antigravity to install and configure **Kadro** automatically.

## 1. Build or Install `kadro`

Option A — Build from source (requires Rust 1.85+):
```bash
git clone https://github.com/Sinfinal/kadro.git
cd kadro
cargo install --path crates/kadro-cli --locked
```

Option B — Download a prebuilt binary from [GitHub Releases](https://github.com/Sinfinal/kadro/releases) and place `kadro` on your `PATH`.

Verify installation:
```bash
kadro --version
kadro catalog templates
```

## 2. Register Kadro MCP Server (5 tools, <950 schema tokens)

### Claude Code
```bash
claude mcp add kadro -- kadro mcp
```

### Codex CLI (`~/.codex/config.toml`)
```toml
[mcp_servers.kadro]
command = "kadro"
args = ["mcp"]
```

### Cursor / Windsurf / Antigravity / Claude Desktop (`mcp.json`)
```json
{
  "mcpServers": {
    "kadro": {
      "command": "kadro",
      "args": ["mcp"]
    }
  }
}
```

## 3. Install the Agent Skill (`SKILL.md`)

Copy `SKILL.md` into your agent's skill directory:
- Claude Code: `~/.claude/skills/kadro/SKILL.md`
- Project-local: `.agents/skills/kadro/SKILL.md`

## 4. Smoke Test

```bash
kadro init og-card --out test-og.kdr
kadro render test-og.kdr --fix --strict --svg test-og.svg --png test-og.png
```
