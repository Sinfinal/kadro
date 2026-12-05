# Kadro Agent Setup Runbook

Paste this into Claude Code, Codex, Cursor, OpenCode, Gemini CLI, or Antigravity to install and configure **Kadro** automatically.

## 1. Build or Install `kadro`

Option A — 1-line SHA256-verified prebuilt binary (zero Rust required):
```bash
# macOS & Linux
curl -fsSL https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.sh | sh
```
```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.ps1 | iex
```

Option B — Build from source (requires Rust 1.85+):
```bash
git clone https://github.com/Sinfinal/kadro.git
cd kadro
cargo install --path crates/kadro-cli --locked
```

Verify installation & embedded fonts:
```bash
kadro doctor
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

### Streamable HTTP MCP Transport (Remote / Shared Agent Server)
```bash
kadro mcp --http 127.0.0.1:7755
# POST http://127.0.0.1:7755/mcp
# GET  http://127.0.0.1:7755/health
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
