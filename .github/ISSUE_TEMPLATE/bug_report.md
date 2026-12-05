---
name: Bug report
about: Report a parser, layout, lint, rendering, PDF, Studio, or MCP bug
title: "[bug] "
labels: bug
---

## Description
A concise summary of what went wrong.

## Minimal `.kdr` Reproduction
```kdr
theme "obsidian"
artboard "Repro" size=800x400 {
  // paste minimal snippet
}
```

## Command & Output
```bash
kadro render repro.kdr --png out.png
```

## Environment
- OS: (Windows / macOS / Linux)
- `kadro --version`:
