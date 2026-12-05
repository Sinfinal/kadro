//! Built-in starter templates & design archetypes for instant one-command generation and AI agent scaffolding.

#[derive(Debug, Clone, Copy)]
pub struct TemplateDef {
    pub id: &'static str,
    pub category: &'static str,
    pub size: &'static str,
    pub description: &'static str,
    pub source: &'static str,
}

pub const TEMPLATES: &[TemplateDef] = &[
    TemplateDef {
        id: "og-card",
        category: "social",
        size: "1280x640",
        description: "GitHub / Twitter Open Graph social preview card with metrics & terminal snippet",
        source: r#"theme "obsidian"

$accent = #6366f1
$emerald = #10b981

artboard "OG Card" size=1280x640 bg=linear(135, #090b12, #12182b) pad=52 gap=28 backdrop=dots {
  row justify=between align=center {
    row gap=12 align=center {
      card fill=alpha($accent, 0.18) border=alpha($accent, 0.45) radius=10 pad=8 {
        icon "layers" size=22 color=#a5b4fc
      }
      text "kadro" size=24 weight=700 color=#f8fafc
      badge "v1.0 • Pure Rust" fill=alpha($accent, 0.2) color=#a5b4fc
    }
    badge "github.com/Sinfinal/kadro" fill=#161c2d border=#2a344a color=#cbd5e1 icon="github"
  }

  row gap=32 grow=1 align=center {
    col gap=18 grow=1 {
      text "Headless Figma for AI Agents" size=48 weight=700 color=#ffffff leading=1.12
      text "Pure-Rust Flexbox/Grid auto-layout, smart architecture diagrams, charts, deterministic visual lint + auto-fix, and SVG/PNG/PDF export." size=18 color=#cbd5e1 leading=1.5 max_w=640
      row gap=14 {
        badge "Zero Chromium" fill=alpha($emerald, 0.16) color=#6ee7b7 icon="zap"
        badge "12 Lint Rules" fill=alpha(#f59e0b, 0.16) color=#fcd34d icon="shield-check"
        badge "5-Tool MCP" fill=alpha(#38bdf8, 0.16) color=#7dd3fc icon="plug"
      }
    }

    window style=terminal title="kadro eval --fix --png" w=460 {
      code lang="bash" line_numbers=false {
        """
        $ kadro eval hero.kdr --fix \
            --svg hero.svg --png hero.png --pdf deck.pdf

        ✓ Parsed 42 nodes (0.4 ms)
        ✓ Taffy layout solved (0.8 ms)
        ✓ Visual lint: 0 errors, 0 warnings
        ✓ Exported SVG + 2x PNG + PDF (11.2 ms)
        """
      }
    }
  }
}
"#,
    },
    TemplateDef {
        id: "architecture",
        category: "diagram",
        size: "1280x720",
        description: "Multi-layer system architecture diagram with smart obstacle-avoiding connectors",
        source: r#"theme "obsidian"

artboard "Architecture" size=1280x720 pad=40 gap=24 backdrop=grid {
  row justify=between align=center {
    col gap=4 {
      text "AI Agent Platform Architecture" size=28 weight=700
      text "End-to-end deterministic control plane, MCP tool sandbox, and observability pipeline" size=14 color=#94a3b8
    }
    row gap=10 {
      badge "TLS 1.3" icon="lock" fill=alpha(#10b981, 0.16) color=#6ee7b7
      badge "99.99% SLA" icon="activity" fill=alpha(#38bdf8, 0.16) color=#7dd3fc
    }
  }

  row gap=68 grow=1 align=center {
    col gap=26 w=240 {
      card #client pad=18 gap=8 border=#38bdf8 accent_bar=#38bdf8 shadow=md {
        row gap=10 align=center {
          icon "terminal" size=20 color=#38bdf8
          text "Coding Agents" size=16 weight=700
        }
        text "Claude Code, Codex, Cursor, Antigravity" size=13 color=#94a3b8
      }
      card #studio pad=18 gap=8 border=#a855f7 accent_bar=#a855f7 shadow=md {
        row gap=10 align=center {
          icon "monitor" size=20 color=#c084fc
          text "Live Studio UI" size=16 weight=700
        }
        text "SSE hot-reload, WCAG & bounds inspector" size=13 color=#94a3b8
      }
    }

    card #gateway pad=22 gap=12 w=270 border=#6366f1 accent_bar=#6366f1 shadow=lg {
      row gap=10 align=center {
        icon "plug" size=22 color=#818cf8
        text "MCP Gateway" size=18 weight=700
      }
      text "JSON-RPC 2.0 stdio + Streamable HTTP" size=13 color=#cbd5e1
      divider
      row gap=8 {
        badge "Auth" fill=alpha(#6366f1, 0.2) color=#a5b4fc
        badge "Quota" fill=alpha(#6366f1, 0.2) color=#a5b4fc
        badge "Audit" fill=alpha(#6366f1, 0.2) color=#a5b4fc
      }
    }

    col gap=48 grow=1 {
      card #engine pad=18 gap=8 border=#10b981 accent_bar=#10b981 shadow=md {
        row gap=10 align=center {
          icon "cpu" size=20 color=#34d399
          text "Pure-Rust Layout & Lint Kernel" size=16 weight=700
        }
        text "Taffy Flexbox/Grid • ttf-parser metrics • 12 deterministic checks" size=13 color=#94a3b8
      }
      row gap=24 {
        card #raster pad=16 gap=6 grow=1 shadow=sm {
          row gap=8 align=center {
            icon "image" size=18 color=#f59e0b
            text "Vector + PNG" size=15 weight=600
          }
          text "SVG, Retina PNG, PDF" size=12 color=#94a3b8
        }
        card #storage pad=16 gap=6 grow=1 shadow=sm {
          row gap=8 align=center {
            icon "database" size=18 color=#ec4899
            text "Snapshot Store" size=15 weight=600
          }
          text "Transactional undo/diff" size=12 color=#94a3b8
        }
      }
    }
  }

  connect #client -> #gateway label="MCP" style=orthogonal color=#38bdf8
  connect #studio -> #gateway label="HTTP" style=orthogonal color=#c084fc
  connect #gateway -> #engine label="AST" style=orthogonal color=#818cf8
  connect #engine -> #raster label="Scene IR" style=orthogonal color=#34d399 from=bottom to=top
  connect #engine -> #storage label="Snapshots" style=orthogonal color=#f472b6 from=bottom to=top
}
"#,
    },
    TemplateDef {
        id: "bento-grid",
        category: "marketing",
        size: "1280x760",
        description: "Modern Apple/Linear-style Bento feature showcase grid",
        source: r#"theme "linear"

artboard "Bento Showcase" size=1280x760 pad=44 gap=22 backdrop=radial_glow {
  row justify=between align=center {
    col gap=4 {
      text "Built for Speed, Precision & AI Workflows" size=32 weight=700
      text "Everything coding agents need to produce verified 2D visuals in a single binary" size=15 color=#9ca3af
    }
    badge "Pure Rust • MIT" icon="sparkles" fill=alpha(#6e75f0, 0.2) color=#a5b4fc
  }

  grid cols=3 gap=18 grow=1 {
    card col_span=2 pad=24 gap=14 shadow=lg border=#2e3346 {
      row justify=between align=center {
        row gap=10 align=center {
          icon "zap" size=22 color=#38bdf8
          text "Sub-15ms Cold-Start Pipeline" size=20 weight=700
        }
        badge "90× faster than Chromium" fill=alpha(#26b57d, 0.16) color=#6ee7b7
      }
      chart type=hbar labels=["Puppeteer + Chrome", "Playwright", "Mermaid CLI", "Kadro (Rust)"] values=[1420, 1180, 890, 11] unit="ms" show_values=true
    }

    card pad=24 gap=12 shadow=lg border=#2e3346 {
      icon "shield-check" size=26 color=#26b57d
      text "12 Visual Lint Rules" size=20 weight=700
      text "Detects text overflow, sibling overlap, canvas clipping, arrow collisions, and WCAG contrast failures automatically." size=14 color=#9ca3af leading=1.5
      spacer
      progress value=100 max=100 label="Auto-Fix Verified" color=#26b57d
    }

    card pad=24 gap=10 shadow=md border=#2e3346 {
      icon "layout" size=24 color=#a78bfa
      text "Real Flexbox & Grid" size=18 weight=700
      text "Powered by Taffy + real TTF glyph metrics so text wraps accurately and cards never collapse." size=13 color=#9ca3af leading=1.5
    }

    card pad=24 gap=10 shadow=md border=#2e3346 {
      icon "plug" size=24 color=#f2ab41
      text "5-Tool MCP Server" size=18 weight=700
      text "Under 950 schema tokens total with transactional snapshots, surgical patching, and SSIM diffing." size=13 color=#9ca3af leading=1.5
    }

    card pad=24 gap=10 shadow=md border=#2e3346 {
      icon "file-code" size=24 color=#f472b6
      text "Multi-Format Export" size=18 weight=700
      text "Export clean SVG, Retina PNG, multi-page vector PDF, React + Tailwind TSX, and W3C design tokens." size=13 color=#9ca3af leading=1.5
    }
  }
}
"#,
    },
    TemplateDef {
        id: "dashboard",
        category: "analytics",
        size: "1280x760",
        description: "SaaS observability dashboard with KPI cards, area chart, donut chart, and table",
        source: r#"theme "obsidian"

component kpi($title, $val, $delta, $col, $ic) {
  card pad=18 gap=8 grow=1 shadow=sm {
    row justify=between align=center {
      text $title size=13 color=#94a3b8 weight=500
      icon $ic size=18 color=$col
    }
    row justify=between align=end {
      text $val size=28 weight=700
      badge $delta fill=alpha($col, 0.16) color=$col
    }
  }
}

artboard "Analytics Dashboard" size=1280x760 pad=36 gap=20 backdrop=dots {
  row justify=between align=center {
    row gap=12 align=center {
      icon "activity" size=24 color=#6366f1
      text "Agent Telemetry Overview" size=24 weight=700
      badge "Live • 24h" fill=alpha(#10b981, 0.18) color=#6ee7b7
    }
    row gap=10 {
      kbd "⌘K"
      badge "Export PDF" icon="download" fill=#1c2335 border=#2a344a color=#e2e8f0
    }
  }

  row gap=16 {
    use kpi("Total Renders", "148.2K", "+24.8%", #a5b4fc, "layers")
    use kpi("Median Latency", "9.4 ms", "-38%", #34d399, "zap")
    use kpi("Lint Pass Rate", "99.4%", "+11.2%", #38bdf8, "shield-check")
    use kpi("Token Savings", "4.4×", "-77%", #fbbf24, "trending-up")
  }

  row gap=18 grow=1 {
    card pad=20 gap=12 grow=2 shadow=md {
      text "Daily Render Throughput (K)" size=16 weight=600
      chart type=area labels=["Mon","Tue","Wed","Thu","Fri","Sat","Sun"] values=[14.2, 18.9, 21.4, 24.8, 29.1, 22.6, 31.5] show_grid=true show_values=true
    }
    card pad=20 gap=12 grow=1 shadow=md {
      text "Output Formats" size=16 weight=600
      chart type=donut labels=["PNG","SVG","PDF","TSX"] values=[48, 31, 13, 8] show_legend=true
    }
  }

  card pad=18 gap=10 shadow=md {
    text "Recent Pipeline Runs" size=15 weight=600
    table headers=["Pipeline", "Theme", "Nodes", "Lint", "Latency"] rows=[["readme-hero.kdr", "obsidian", "34", "0 errors", "8.2 ms"], ["pitch-deck.kdr", "paper", "118", "0 errors (auto-fixed 2)", "19.4 ms"], ["arch-v2.kdr", "blueprint", "52", "0 errors", "11.1 ms"]] zebra=true compact=true
  }
}
"#,
    },
    TemplateDef {
        id: "pitch-deck",
        category: "slides",
        size: "1280x720",
        description: "Multi-artboard 3-slide presentation deck ready for multi-page vector PDF export",
        source: r#"theme "paper"

artboard "Slide 1 — Cover" size=1280x720 bg=linear(135, #0f172a, #1e1b4b) pad=64 gap=24 justify=center backdrop=dots {
  badge "SERIES A • TECHNICAL OVERVIEW" fill=alpha(#818cf8, 0.2) color=#c7d2fe
  text "Designing With Deterministic Precision" size=54 weight=700 color=#ffffff leading=1.12 max_w=920
  text "Why pure-Rust layout engines and visual linters replace 400 MB headless browsers in modern AI workflows." size=22 color=#cbd5e1 leading=1.45 max_w=780
  spacer h=12
  row gap=16 align=center {
    avatar "SF" size=44 color=#6366f1
    col gap=2 {
      text "Sinfinal Engineering" size=16 weight=600 color=#f8fafc
      text "December 2026 • Built with Kadro" size=13 color=#94a3b8
    }
  }
}

artboard "Slide 2 — The Problem" size=1280x720 pad=56 gap=28 {
  row justify=between align=center {
    text "01 / Why Current Agent Visuals Break" size=32 weight=700
    badge "Slide 2 of 3" fill=#e2e8f0 color=#334155
  }
  row gap=22 grow=1 {
    card pad=24 gap=12 grow=1 shadow=sm border=#e2e8f0 {
      icon "alert-triangle" size=28 color=#e11d48
      text "Raw Hand-Coded SVG" size=20 weight=700
      text "LLMs guess pixel coordinates blind without glyph metrics — causing clipped titles, colliding boxes, and unreadable contrast." size=15 color=#475569 leading=1.55
    }
    card pad=24 gap=12 grow=1 shadow=sm border=#e2e8f0 {
      icon "hard-drive" size=28 color=#d97706
      text "Headless Chromium Stack" size=20 weight=700
      text "Puppeteer + Chrome adds 450 MB of binaries, 1.5s cold starts, flaky system fonts, and high CI memory bills." size=15 color=#475569 leading=1.55
    }
    card pad=24 gap=12 grow=1 shadow=sm border=#e2e8f0 {
      icon "lock" size=28 color=#4f46e5
      text "Desktop Figma Bridges" size=20 weight=700
      text "Require GUI app sessions, paid plugins, rate limits, and cannot run deterministically in headless CI pipelines." size=15 color=#475569 leading=1.55
    }
  }
}

artboard "Slide 3 — Traction & Benchmarks" size=1280x720 pad=56 gap=24 {
  row justify=between align=center {
    text "02 / 90× Faster, 4× Fewer Tokens" size=32 weight=700
    badge "Slide 3 of 3" fill=#e2e8f0 color=#334155
  }
  row gap=24 grow=1 {
    card pad=24 gap=14 grow=2 shadow=sm border=#e2e8f0 {
      text "Token Budget per Complex Diagram" size=18 weight=600
      chart type=bar labels=["Raw SVG", "HTML+CSS", "Mermaid+Fix", "Kadro DSL"] values=[1920, 1480, 640, 390] unit="tok" show_values=true
    }
    card pad=24 gap=14 grow=1 shadow=sm border=#e2e8f0 {
      text "Key Wins" size=18 weight=600
      text "✓ Single self-contained Rust binary" size=15 color=#0f172a
      text "✓ Embedded OFL fonts (zero drift)" size=15 color=#0f172a
      text "✓ 12 visual lint checks + auto-fix" size=15 color=#0f172a
      text "✓ Native SVG, PNG, PDF & TSX" size=15 color=#0f172a
    }
  }
}
"#,
    },
    TemplateDef {
        id: "sketch-whiteboard",
        category: "diagram",
        size: "1200x680",
        description: "Excalidraw-style hand-drawn whiteboard system sketch",
        source: r#"theme "sketch"

artboard "Whiteboard Sketch" size=1200x680 pad=44 gap=26 sketch=true {
  row justify=between align=center {
    col gap=4 {
      text "RAG + Agent Loop Whiteboard" size=30 weight=700
      text "Hand-drawn deterministic sketch mode — zero Excalidraw browser needed" size=14 color=#52525b
    }
    badge "sketch=true" fill=#dbeafe color=#1d4ed8 border=#1d4ed8
  }

  row gap=60 grow=1 align=center {
    card #prompt pad=20 gap=8 w=210 fill=#fef3c7 border=#18181b {
      text "1. User Prompt" size=17 weight=700
      text "Task + repo constraints" size=13 color=#3f3f46
    }

    card #planner pad=20 gap=8 w=240 fill=#dbeafe border=#18181b {
      text "2. Agent Planner" size=17 weight=700
      text "Decompose into deterministic tool calls" size=13 color=#3f3f46
    }

    col gap=44 grow=1 {
      card #tools pad=18 gap=6 fill=#dcfce7 border=#18181b {
        text "3a. MCP Tools" size=16 weight=700
        text "Kadro render + lint + patch" size=13 color=#3f3f46
      }
      card #verify pad=18 gap=6 fill=#fce7f3 border=#18181b {
        text "3b. Visual Gate" size=16 weight=700
        text "WCAG + overlap + clip verification" size=13 color=#3f3f46
      }
    }
  }

  connect #prompt -> #planner label="intent" style=sketch color=#18181b
  connect #planner -> #tools label="call" style=sketch color=#1d4ed8
  connect #tools -> #verify label="check" style=sketch color=#15803d
  connect #verify -> #planner label="auto-fix loop" style=sketch dashed=true color=#be123c from=left to=bottom
}
"#,
    },
    TemplateDef {
        id: "mobile-ui",
        category: "ui",
        size: "1200x760",
        description: "Mobile app wireframe & product showcase inside crisp device frame",
        source: r#"theme "obsidian"

artboard "Mobile Showcase" size=1200x760 pad=48 gap=40 direction=row align=center backdrop=radial_glow {
  col gap=18 grow=1 {
    badge "MOBILE DESIGN SPEC" icon="smartphone" fill=alpha(#6366f1, 0.2) color=#a5b4fc
    text "Ship Pixel-Checked Mobile Mockups Directly From Your Agent" size=40 weight=700 leading=1.15
    text "Build device frames, component cards, progress gauges, and verified contrast tokens in seconds without leaving your terminal." size=17 color=#cbd5e1 leading=1.55
    row gap=14 {
      card pad=16 gap=6 grow=1 {
        text "4.5:1+" size=26 weight=700 color=#34d399
        text "WCAG AA Verified" size=13 color=#94a3b8
      }
      card pad=16 gap=6 grow=1 {
        text "3×" size=26 weight=700 color=#38bdf8
        text "Retina PNG Export" size=13 color=#94a3b8
      }
    }
  }

  window style=phone title="9:41" w=340 h=640 {
    col gap=14 pad=16 {
      row justify=between align=center {
        col gap=2 {
          text "Good evening," size=12 color=#94a3b8
          text "Sinfinal" size=20 weight=700
        }
        avatar "SF" size=36 color=#6366f1 status=#10b981
      }
      card fill=linear(135, #4f46e5, #7c3aed) pad=18 gap=8 radius=16 {
        text "Monthly Token Budget" size=12 color=#e0e7ff
        text "$14.80 / $50.00" size=24 weight=700 color=#ffffff
        progress value=30 max=100 color=#34d399
      }
      text "Active Agents" size=14 weight=600 color=#cbd5e1
      card pad=12 gap=4 radius=12 {
        row justify=between align=center {
          text "Kadro Build Loop" size=14 weight=600
          badge "Running" fill=alpha(#10b981, 0.2) color=#6ee7b7
        }
        text "42 tests passed • 0 lint errors" size=12 color=#94a3b8
      }
      card pad=12 gap=4 radius=12 {
        row justify=between align=center {
          text "Docs Visual QA" size=14 weight=600
          badge "Queued" fill=alpha(#f59e0b, 0.2) color=#fcd34d
        }
        text "8 showcase PNGs ready" size=12 color=#94a3b8
      }
    }
  }
}
"#,
    },
    TemplateDef {
        id: "comparison-table",
        category: "docs",
        size: "1200x620",
        description: "Crisp benchmark & feature comparison matrix card for READMEs",
        source: r#"theme "vercel"

artboard "Comparison Matrix" size=1200x620 pad=44 gap=24 backdrop=grid {
  row justify=between align=center {
    col gap=6 {
      text "How Kadro Compares" size=32 weight=700
      text "Headless pure-Rust visual engine vs browser & desktop stacks" size=15 color=#a1a1aa
    }
    badge "Benchmark Suite v1.0" icon="gauge" fill=#1a1a1a border=#3f3f46 color=#ffffff
  }

  table headers=["Capability", "Raw LLM SVG", "Puppeteer / Chrome", "Figma MCP", "Kadro (Pure Rust)"] rows=[["Cold Start Latency", "0 ms (broken)", "~1,400 ms", "~800 ms + GUI", "8–14 ms"], ["Binary / Install Size", "0 MB", "~480 MB", "Desktop App", "~4 MB binary"], ["Auto-Layout (Flex/Grid)", "None (manual x,y)", "Full CSS", "Figma Auto-Layout", "Native Taffy Engine"], ["Visual Lint + Auto-Fix", "None", "Manual Vision LLM", "None", "12 Deterministic Rules"], ["Offline / CI Ready", "Yes", "Heavy Docker", "No (GUI required)", "100% Standalone"], ["Exports", "SVG only", "PNG / PDF", "Figma API", "SVG / PNG / PDF / TSX"]] zebra=true
}
"#,
    },
    TemplateDef {
        id: "code-card",
        category: "dev",
        size: "1100x620",
        description: "Carbon/Ray.so-style syntax-highlighted code showcase card",
        source: r#"theme "catppuccin"

artboard "Code Card" size=1100x620 bg=linear(135, #1e1e2e, #312e81) pad=52 justify=center align=center backdrop=radial_glow {
  window style=mac title="crates/kadro-lint/src/lib.rs" w=960 shadow=xl {
    code lang="rust" line_numbers=true highlight="6,7,8" {
      """
      pub fn verify_and_fix(doc: &mut Document) -> LintReport {
          let mut report = lint_document(doc);
          for pass in 0..MAX_FIX_PASSES {
              if report.error_count() == 0 { break; }
              apply_deterministic_fixes(doc, &report);
              // Binary-search HSL luminance for WCAG AA >= 4.5:1
              // Expand overflowing frames + reroute colliding arrows
              report = lint_document(doc);
          }
          report
      }
      """
    }
  }
}
"#,
    },
    TemplateDef {
        id: "changelog-card",
        category: "social",
        size: "1200x675",
        description: "Product release / changelog announcement card for X & GitHub Releases",
        source: r#"theme "obsidian"

artboard "Release v1.0" size=1200x675 bg=linear(135, #090b12, #17153b) pad=52 gap=24 backdrop=dots {
  row justify=between align=center {
    badge "RELEASE ANNOUNCEMENT" icon="rocket" fill=alpha(#6366f1, 0.22) color=#a5b4fc
    text "December 2026" size=14 color=#94a3b8
  }
  text "Kadro v1.0 is Here" size=52 weight=700 color=#ffffff
  text "Pure-Rust headless vector design engine, auto-layout, charts, visual linter & MCP server." size=19 color=#cbd5e1 max_w=820

  grid cols=2 gap=18 grow=1 {
    card pad=20 gap=8 {
      row gap=10 align=center {
        icon "layout" size=20 color=#818cf8
        text "Taffy Flexbox & Grid" size=17 weight=700
      }
      text "Real glyph metrics via ttf-parser with embedded IBM Plex Sans & JetBrains Mono." size=13 color=#94a3b8 leading=1.45
    }
    card pad=20 gap=8 {
      row gap=10 align=center {
        icon "shield-check" size=20 color=#34d399
        text "Deterministic Auto-Fix Lint" size=17 weight=700
      }
      text "Catches and repairs WCAG contrast, text overflow, overlaps, clipping & arrow collisions." size=13 color=#94a3b8 leading=1.45
    }
    card pad=20 gap=8 {
      row gap=10 align=center {
        icon "bar-chart" size=20 color=#38bdf8
        text "8 Pure-Vector Chart Types" size=17 weight=700
      }
      text "Bar, HBar, Line, Area, Donut, Sparkline, Radar & Heatmap with zero headless Chrome." size=13 color=#94a3b8 leading=1.45
    }
    card pad=20 gap=8 {
      row gap=10 align=center {
        icon "plug" size=20 color=#f59e0b
        text "5-Tool MCP + Live Studio" size=17 weight=700
      }
      text "Drop-in MCP server (<950 tokens) plus live hot-reload browser inspector." size=13 color=#94a3b8 leading=1.45
    }
  }
}
"#,
    },
    TemplateDef {
        id: "erd-schema",
        category: "diagram",
        size: "1200x680",
        description: "Database Entity-Relationship Diagram (ERD) with crow's-foot connectors",
        source: r#"theme "blueprint"

artboard "ERD Schema" size=1200x680 pad=42 gap=24 backdrop=blueprint {
  row justify=between align=center {
    col gap=4 {
      text "Core Relational Schema (PostgreSQL 17)" size=28 weight=700
      text "Users, Workspaces, Scenes, and Audit Snapshots" size=14 color=#7dd3fc
    }
    badge "ERD • 4 Tables" icon="database" fill=alpha(#38bdf8, 0.2) color=#bae6fd
  }

  row gap=60 grow=1 align=center {
    card #users pad=16 gap=8 w=235 {
      row justify=between align=center {
        text "users" size=16 weight=700 color=#7dd3fc
        badge "PK" fill=alpha(#38bdf8, 0.2) color=#bae6fd
      }
      divider
      text "id: uuid (PK)" size=13 font=mono
      text "handle: text UNIQUE" size=13 font=mono
      text "email: text NOT NULL" size=13 font=mono
      text "created_at: timestamptz" size=13 font=mono color=#93c5fd
    }

    card #projects pad=16 gap=8 w=255 {
      row justify=between align=center {
        text "projects" size=16 weight=700 color=#7dd3fc
        badge "1:N" fill=alpha(#34d399, 0.2) color=#6ee7b7
      }
      divider
      text "id: uuid (PK)" size=13 font=mono
      text "owner_id: uuid (FK)" size=13 font=mono color=#fcd34d
      text "name: text NOT NULL" size=13 font=mono
      text "theme: text DEFAULT 'obsidian'" size=13 font=mono color=#93c5fd
    }

    col gap=48 grow=1 {
      card #scenes pad=16 gap=8 {
        text "scenes" size=16 weight=700 color=#7dd3fc
        divider
        text "id: uuid (PK)  |  project_id: uuid (FK)" size=13 font=mono
        text "dsl_source: text  |  version: int" size=13 font=mono color=#93c5fd
      }
      card #snapshots pad=16 gap=8 {
        text "lint_snapshots" size=16 weight=700 color=#7dd3fc
        divider
        text "id: uuid (PK)  |  scene_id: uuid (FK)" size=13 font=mono
        text "ssim_score: float8  |  errors: int" size=13 font=mono color=#93c5fd
      }
    }
  }

  connect #users -> #projects label="1 : N" style=orthogonal arrow=crow color=#38bdf8
  connect #projects -> #scenes label="1 : N" style=orthogonal arrow=crow color=#34d399
  connect #scenes -> #snapshots label="1 : N" style=orthogonal arrow=crow color=#fbbf24
}
"#,
    },
    TemplateDef {
        id: "pricing",
        category: "marketing",
        size: "1200x680",
        description: "3-tier SaaS pricing comparison cards",
        source: r#"theme "paper"

artboard "Pricing" size=1200x680 pad=48 gap=28 align=center {
  col gap=8 align=center {
    badge "SIMPLE PRICING" fill=alpha(#4f46e5, 0.12) color=#4f46e5
    text "Built for Solo Builders & Scale Teams" size=36 weight=700 align=center
    text "Open-source core forever under MIT. Upgrade only for hosted team sync." size=16 color=#64748b align=center
  }

  row gap=22 grow=1 align=stretch w=100% {
    card pad=28 gap=14 grow=1 shadow=sm border=#e2e8f0 {
      text "Open Source" size=18 weight=700
      text "$0" size=42 weight=700
      text "Forever free • MIT License" size=13 color=#64748b
      divider
      text "✓ Pure-Rust CLI + MCP Server" size=14
      text "✓ All 12 themes & 120+ icons" size=14
      text "✓ SVG, PNG, PDF & TSX export" size=14
      text "✓ 12 visual lint & auto-fix rules" size=14
    }

    card pad=28 gap=14 grow=1 shadow=lg border=#4f46e5 accent_bar=#4f46e5 {
      row justify=between align=center {
        text "Pro Studio" size=18 weight=700 color=#4f46e5
        badge "Popular" fill=#4f46e5 color=#ffffff
      }
      text "$19/mo" size=42 weight=700
      text "For teams automating visual QA" size=13 color=#64748b
      divider
      text "✓ Everything in Open Source" size=14
      text "✓ Shared component & token registry" size=14
      text "✓ GitHub PR visual diff bot" size=14
      text "✓ Custom brand font hosting" size=14
    }

    card pad=28 gap=14 grow=1 shadow=sm border=#e2e8f0 {
      text "Enterprise" size=18 weight=700
      text "Custom" size=42 weight=700
      text "Air-gapped & dedicated SLA" size=13 color=#64748b
      divider
      text "✓ Self-hosted SSO & audit logs" size=14
      text "✓ Brand compliance rule packs" size=14
      text "✓ Dedicated rendering cluster" size=14
      text "✓ 24/7 engineering support" size=14
    }
  }
}
"#,
    },
    TemplateDef {
        id: "resume",
        category: "docs",
        size: "794x1123",
        description: "Clean A4 single-page vector PDF developer resume",
        source: r#"theme "editorial"

artboard "Resume A4" size=794x1123 pad=48 gap=20 backdrop=none {
  row justify=between align=end {
    col gap=4 {
      text "Alex Chen" size=34 weight=700
      text "Principal Systems & AI Tooling Engineer" size=16 color=#c2410c weight=600
    }
    col gap=3 align=end {
      text "github.com/Sinfinal • alex@example.dev" size=12 color=#57534e font=mono
      text "San Francisco / Remote" size=12 color=#57534e
    }
  }
  divider

  col gap=8 {
    text "SUMMARY" size=12 weight=700 color=#c2410c
    text "Systems engineer specializing in high-performance Rust developer tooling, AI agent runtimes, deterministic verification engines, and vector graphics pipelines." size=13 color=#292524 leading=1.55
  }

  col gap=12 {
    text "EXPERIENCE" size=12 weight=700 color=#c2410c
    card pad=16 gap=6 border=#ded6c9 {
      row justify=between align=center {
        text "Staff Engineer — Core Agent Infrastructure" size=15 weight=700
        text "2024 — Present" size=12 color=#57534e font=mono
      }
      text "• Architected pure-Rust layout & visual verification kernel cutting agent token cost by 77%." size=13 color=#44403c leading=1.45
      text "• Built MCP protocol gateway serving 2M+ daily tool calls at p99 latency under 12 ms." size=13 color=#44403c leading=1.45
      text "• Replaced 480 MB headless Chrome farms with deterministic static binary rendering across CI." size=13 color=#44403c leading=1.45
    }
    card pad=16 gap=6 border=#ded6c9 {
      row justify=between align=center {
        text "Senior Systems Engineer — Distributed Runtime" size=15 weight=700
        text "2021 — 2024" size=12 color=#57534e font=mono
      }
      text "• Led Linux kernel hotpatch synthesis & automated CVE verification pipeline." size=13 color=#44403c leading=1.45
      text "• Designed zero-copy RPC telemetry bus handling 180k events/sec per node." size=13 color=#44403c leading=1.45
    }
  }

  col gap=12 {
    text "OPEN SOURCE HIGHLIGHTS" size=12 weight=700 color=#c2410c
    row gap=14 {
      card pad=14 gap=5 grow=1 border=#ded6c9 {
        text "Kadro — Headless Design Engine" size=14 weight=700
        text "Pure-Rust Flexbox/Grid layout, 8 vector charts, 12 WCAG/visual lint rules, PDF & MCP server." size=12.5 color=#44403c leading=1.45
      }
      card pad=14 gap=5 grow=1 border=#ded6c9 {
        text "PatchWeaver — Kernel CVE Synthesizer" size=14 weight=700
        text "Automated kpatch generation & RAG-assisted verification for Anolis OS ANCK kernels." size=12.5 color=#44403c leading=1.45
      }
    }
  }

  col gap=10 {
    text "CORE STACK" size=12 weight=700 color=#c2410c
    row gap=8 wrap=true {
      badge "Rust" fill=#f4f0e8 border=#ded6c9 color=#1c1917
      badge "TypeScript" fill=#f4f0e8 border=#ded6c9 color=#1c1917
      badge "Go" fill=#f4f0e8 border=#ded6c9 color=#1c1917
      badge "Python" fill=#f4f0e8 border=#ded6c9 color=#1c1917
      badge "MCP / JSON-RPC" fill=#f4f0e8 border=#ded6c9 color=#1c1917
      badge "SVG / PDF / Skia" fill=#f4f0e8 border=#ded6c9 color=#1c1917
      badge "Linux Kernel" fill=#f4f0e8 border=#ded6c9 color=#1c1917
    }
  }

  col gap=6 {
    text "EDUCATION" size=12 weight=700 color=#c2410c
    row justify=between align=center {
      text "M.S. in Computer Science — Distributed Systems & Compilers" size=13.5 weight=600
      text "2019 — 2021" size=12 color=#57534e font=mono
    }
  }
}
"#,
    },
    TemplateDef {
        id: "roadmap",
        category: "product",
        size: "1280x720",
        description: "Product release roadmap with horizontal timeline track, KPI sparkline stats, callout, and QR code",
        source: r#"theme "obsidian"

artboard "Product Roadmap" size=1280x720 pad=44 gap=22 backdrop=dots {
  row justify=between align=center {
    col gap=6 {
      badge "2026 RELEASE ROADMAP" icon="rocket" color=#a5b4fc
      text "Kadro Pure-Rust Design Engine" size=32 weight=700
    }
    qr "https://github.com/Sinfinal/kadro" size=88 label="github.com/Sinfinal/kadro"
  }

  grid cols=4 gap=16 {
    stat label="Layout Solve" value="1.7 ms" delta="-74x" trend=[131, 64, 22, 8, 3, 1.7] color=#34d399 icon="zap" shadow=sm
    stat label="Built-in Widgets" value="25+" delta="+5 new" trend=[12, 16, 20, 25] color=#818cf8 icon="layers" shadow=sm
    stat label="Visual Checks" value="12 rules" delta="WCAG AA" trend=[4, 7, 10, 12] color=#38bdf8 icon="shield-check" shadow=sm
    stat label="Runtime Deps" value="Zero" delta="7.8 MB" trend=[480, 120, 35, 8] color=#fbbf24 icon="package" shadow=sm
  }

  timeline dir=horizontal items=[
    { date: "v1.0", title: "Core Engine", desc: "Taffy Flexbox/Grid, 12 themes, 8 vector charts, 12 lint rules, 5-tool MCP", status: "done" },
    { date: "v1.1", title: "Docs & Studio 2.0", desc: "QR, Callout, Timeline, Tree, Stat, Mermaid ERD/State, OG CLI & Diff Studio", status: "active" },
    { date: "v1.2", title: "WASM Playground", desc: "Zero-install in-browser Rust WASM compiler hosted on GitHub Pages", status: "planned" },
    { date: "v1.3", title: "Enterprise Hardening", desc: "Fuzzing suite, CJK showcase, MCP HTTP transport & CI regression gates", status: "planned" },
  ]

  callout type=tip title="Agent-First Visual Engineering" text="Every release ships deterministic sub-3ms SVG generation, Retina PNG rasterization, multi-page vector PDF, and automatic WCAG AA visual auto-repair."
}
"#,
    },
    TemplateDef {
        id: "repo-overview",
        category: "developer",
        size: "1280x760",
        description: "Developer repository architecture card with vector file tree, callouts, KPI stats, and CLI snippet",
        source: r#"theme "linear"

artboard "Repository Architecture" size=1280x760 pad=42 gap=20 backdrop=grid {
  row justify=between align=center {
    col gap=6 {
      badge "WORKSPACE OVERVIEW" icon="folder" color=#a5b4fc
      text "Kadro — 9-Crate Pure-Rust Architecture" size=30 weight=700
    }
    badge "Edition 2024 • MIT" icon="shield-check" color=#34d399
  }

  row gap=20 grow=1 {
    tree title="kadro/" grow=1 items=[
      "crates/",
      "  kadro-core/      # Scene IR, WCAG color math, 12 themes, 125+ icons",
      "  kadro-dsl/       # Lexer, parser, eval, Mermaid (4 kinds), GBNF",
      "  kadro-layout/    # Embedded OFL fonts, Taffy Flex/Grid, router",
      "  kadro-lint/      # 12 deterministic visual checks + auto-fixer",
      "  kadro-render/    # SVG 1.1, 8 charts, QR, Retina PNG, vector PDF",
      "  kadro-export/    # React/Tailwind TSX, HTML viewer, W3C & CSS tokens",
      "  kadro-mcp/       # Ultra-lean 5-tool JSON-RPC 2.0 stdio server",
      "  kadro-studio/    # Embedded Live Studio 2.0 with Diff & Hot Reload",
      "  kadro-cli/       # Single static binary (render/og/lint/diff/serve)",
      "Cargo.toml         # Unified workspace & release LTO profile",
      "SKILL.md           # Drop-in agent skill for Claude, Codex, Cursor",
    ]

    col gap=16 w=440 {
      grid cols=2 gap=14 {
        stat label="Binary Size" value="7.8 MB" delta="Static" color=#34d399 shadow=sm
        stat label="MCP Schema" value="<1k tok" delta="5 tools" color=#818cf8 shadow=sm
      }

      code lang="bash" title="Quick Start CLI" line_numbers=false {
        """
kadro init roadmap -o plan.kdr
kadro render plan.kdr --fix --png plan.png
kadro og --title "Ship Faster" --png og.png
kadro serve plan.kdr --port 7744
"""
      }

      callout type=info title="Mermaid Upgrade Path" text="Convert existing flowchart, sequenceDiagram, erDiagram, and stateDiagram-v2 files directly into editable .kdr scenes."
    }
  }
}
"#,
    },
    TemplateDef {
        id: "kanban-sprint",
        category: "product",
        size: "1280x720",
        description: "Engineering sprint Kanban board with priority columns, KPI stats, and editorial team quote",
        source: r#"theme "obsidian"

artboard "Engineering Sprint Board" size=1280x720 pad=42 gap=20 backdrop=dots {
  row justify=between align=center {
    col gap=4 {
      badge "SPRINT 42 • Q4" icon="layers" color=#a5b4fc
      text "Kadro Core & Ecosystem Delivery" size=28 weight=700
    }
    badge "8 / 11 Completed" icon="check-circle" color=#34d399
  }

  kanban grow=1 columns=[
    {
      title: "Backlog",
      color: #94a3b8,
      cards: [
        { title: "Figma REST Import Bridge", tag: "Import", meta: "2 pts" },
        { title: "Interactive SVG Hover Tooltips", tag: "Web", meta: "3 pts" },
        { title: "Multi-theme Brand Kit Presets", tag: "Design", meta: "2 pts" },
      ]
    },
    {
      title: "In Progress",
      color: #818cf8,
      cards: [
        { title: "VS Code TextMate Grammar & Snippets", tag: "DX", meta: "3 pts", color: #38bdf8 },
        { title: "Markdown Fence Auto-Embedder CLI", tag: "CLI", meta: "5 pts", color: #818cf8 },
      ]
    },
    {
      title: "Shipped",
      color: #34d399,
      cards: [
        { title: "Pure-Rust WASM Playground on Pages", tag: "v1.2", meta: "10.5 ms", color: #34d399 },
        { title: "Streamable HTTP MCP Transport", tag: "v1.3", meta: "5 tools", color: #34d399 },
        { title: "CJK Kinsoku Shori Line Breaking", tag: "v1.3", meta: "58 tests", color: #34d399 },
      ]
    },
  ]

  quote "Replacing headless Chromium with Kadro cut our docs diagram CI job from 48 seconds to 1.4 seconds — with zero visual regressions." author="Elena Vance" role="Staff Infrastructure Engineer" avatar="EV" color=#818cf8
}
"#,
    },
    TemplateDef {
        id: "onboarding-flow",
        category: "product",
        size: "1280x680",
        description: "Developer onboarding flow with horizontal numbered stepper, callout, testimonial quote, and QR link",
        source: r#"theme "linear"

artboard "Zero-to-Verified Visuals in 60 Seconds" size=1280x680 pad=46 gap=24 backdrop=radial_glow {
  row justify=between align=center {
    col gap=6 {
      badge "DEVELOPER WORKFLOW" icon="zap" color=#a5b4fc
      text "From Prompt to Pixel-Verified Artifacts" size=32 weight=700
    }
    qr "https://sinfinal.github.io/kadro/" size=86 label="Try WASM Live"
  }

  steps dir=horizontal active=3 color=#818cf8 items=[
    { title: "Install Binary", desc: "1-line shell/PowerShell installer or cargo install" },
    { title: "Author or Import", desc: "Write .kdr DSL or upgrade Mermaid diagrams" },
    { title: "Auto-Fix Lint", desc: "12 deterministic WCAG & geometry checks" },
    { title: "Ship Everywhere", desc: "SVG, Retina PNG, Vector PDF & React TSX" },
  ]

  row gap=20 grow=1 {
    col gap=14 grow=1 {
      quote "Kadro gives our AI agents actual layout physics and WCAG contrast math instead of guessing SVG coordinates blind." author="Marcus Chen" role="AI Platform Lead" avatar="MC" color=#38bdf8 shadow=sm
      code lang="bash" title="Install & Automate in CI" line_numbers=false {
        """
curl -fsSL https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.sh | sh
kadro watch docs/diagrams/ --out-dir docs/assets/ --svg --png --fix
"""
      }
    }
    col gap=14 w=450 {
      callout type=tip title="GitHub Action Ready" text="Drop uses: Sinfinal/kadro@v1.4.0 into CI to render docs diagrams and gate PRs on WCAG & lint."
      callout type=info title="Presenter Mode HTML" text="Export multi-artboard slide decks with --html for fullscreen keyboard presentations & slide overview grids."
    }
  }
}
"#,
    },
    TemplateDef {
        id: "incident-postmortem",
        category: "sre",
        size: "1280x760",
        description: "SRE incident postmortem report with severity callout, MTTR KPI sparklines, timeline, and root-cause patch",
        source: r#"theme "obsidian"

artboard "INC-2048 Postmortem — Checkout Pool Exhaustion" size=1280x760 pad=42 gap=18 backdrop=dots {
  row justify=between align=center {
    col gap=4 {
      badge "SEV-1 RESOLVED • US-EAST-1" icon="alert-triangle" color=#fda4af
      text "INC-2048: Connection Pool Saturation & Automated Recovery" size=26 weight=700
    }
    badge "MTTR: 14 min" icon="check-circle" color=#34d399
  }

  callout type=danger title="Root Cause Summary" text="A retry storm after a 2.1s primary failover exhausted the 120-connection PgBouncer pool because exponential backoff jitter was disabled in checkout-worker v4.18.2."

  row gap=14 {
    stat label="MTTR" value="14 min" delta="-62% YoY" trend=[38, 29, 21, 14] color=#34d399 icon="clock" grow=1
    stat label="PEAK 5XX RATE" value="4.8%" delta="0.00% now" trend=[0.1, 4.8, 1.2, 0.0] color=#fb7185 icon="activity" grow=1
    stat label="AFFECTED ORDERS" value="1,420" delta="100% replayed" trend=[0, 820, 600, 0] color=#fbbf24 icon="shield-alert" grow=1
    stat label="POOL HEADROOM" value="78%" delta="+45% cap" trend=[12, 24, 60, 78] color=#38bdf8 icon="database" grow=1
  }

  timeline dir=horizontal items=[
    { date: "03:12 UTC", title: "Failover Triggered", desc: "AZ-a primary stepped down cleanly in 2.1s", status: "done" },
    { date: "03:14 UTC", title: "Pool Saturated", desc: "Synchronized retries pinned 120/120 conns", status: "done" },
    { date: "03:19 UTC", title: "Mitigation Applied", desc: "Traffic shed + PgBouncer pool doubled", status: "done" },
    { date: "03:26 UTC", title: "Full Recovery", desc: "p99 latency & 5xx returned to baseline", status: "active" },
  ]

  row gap=16 grow=1 {
    code lang="diff" title="PR #4892 — Restore Decorrelated Jitter & Cap Retries" grow=1 line_numbers=true {
      """
- let delay = Duration::from_millis(250 * 2u64.pow(attempt));
+ let cap = 250 * 2u64.pow(attempt.min(4));
+ let delay = Duration::from_millis(rng.gen_range(50..=cap));
+ client.set_max_in_flight_retries(32);
"""
    }
    col gap=12 w=400 {
      callout type=tip title="Permanent Safeguards" text="Enabled adaptive concurrency limits + chaos drill for primary failover in staging CI."
      callout type=info title="Follow-Up Actions" text="3 Jira action items assigned (P0 jitter fix merged, P1 pool alert threshold lowered to 70%)."
    }
  }
}
"#,
    },
    TemplateDef {
        id: "microservices-mesh",
        category: "diagram",
        size: "1280x720",
        description: "Multi-tier cloud microservices & event-driven topology with obstacle-avoiding connectors and SLA badges",
        source: r#"theme "blueprint"

artboard "Cloud Event-Driven Microservices Topology" size=1280x720 pad=42 gap=24 backdrop=blueprint {
  row justify=between align=center {
    col gap=4 {
      badge "PRODUCTION TOPOLOGY • MULTI-AZ" icon="cloud" color=#7dd3fc
      text "Edge Gateway, Domain Services & Event Backbone" size=28 weight=700
    }
    row gap=10 {
      badge "99.99% SLA" icon="shield-check" color=#34d399
      badge "p99 < 18ms" icon="zap" color=#fbbf24
    }
  }

  row gap=72 grow=1 align=center {
    col gap=18 w=210 {
      card #edge pad=16 gap=6 border=#38bdf8 accent_bar=#38bdf8 shadow=md {
        row justify=between align=center {
          text "Edge CDN" size=16 weight=700
          icon "globe" size=18 color=#38bdf8
        }
        text "WAF, TLS 1.3 & Anycast PoPs" size=12 color=$muted
      }
      card #mobile pad=16 gap=6 border=#818cf8 accent_bar=#818cf8 shadow=md {
        row justify=between align=center {
          text "SDK Clients" size=16 weight=700
          icon "smartphone" size=18 color=#818cf8
        }
        text "Web, iOS, CLI & MCP Agents" size=12 color=$muted
      }
    }

    card #gw pad=18 gap=8 w=220 border=#7dd3fc accent_bar=#7dd3fc shadow=lg {
      badge "API GATEWAY" icon="server" color=#7dd3fc
      text "Envoy + Rust Auth" size=17 weight=700
      text "Rate limits, JWT verify, mTLS mesh routing" size=12 color=$muted
    }

    col gap=16 w=240 {
      card #auth pad=14 gap=4 border=#34d399 accent_bar=#34d399 shadow=md {
        text "Identity Service" size=15 weight=700
        text "OAuth2, OIDC & RBAC policy" size=12 color=$muted
      }
      card #orders pad=14 gap=4 border=#fbbf24 accent_bar=#fbbf24 shadow=md {
        text "Billing & Orders" size=15 weight=700
        text "Idempotent ledger & webhooks" size=12 color=$muted
      }
      card #search pad=14 gap=4 border=#c084fc accent_bar=#c084fc shadow=md {
        text "Vector Search" size=15 weight=700
        text "Hybrid BM25 + HNSW index" size=12 color=$muted
      }
    }

    col gap=16 grow=1 {
      card #redis pad=14 gap=4 border=#fb7185 accent_bar=#fb7185 shadow=md {
        text "Redis Cluster" size=15 weight=700
        text "Sub-ms sessions & token bucket" size=12 color=$muted
      }
      card #kafka pad=14 gap=4 border=#f472b6 accent_bar=#f472b6 shadow=md {
        text "Kafka Event Bus" size=15 weight=700
        text "Partitioned audit & CDC log" size=12 color=$muted
      }
      card #pg pad=14 gap=4 border=#38bdf8 accent_bar=#38bdf8 shadow=md {
        text "PostgreSQL HA" size=15 weight=700
        text "Synchronous standby + PITR" size=12 color=$muted
      }
    }
  }

  connect #edge -> #gw label="HTTPS" style=orthogonal color=#38bdf8
  connect #mobile -> #gw label="gRPC" style=orthogonal color=#818cf8
  connect #gw -> #auth label="mTLS" style=orthogonal color=#34d399
  connect #gw -> #orders label="gRPC" style=orthogonal color=#fbbf24
  connect #gw -> #search label="HTTP/2" style=orthogonal color=#c084fc
  connect #auth -> #redis label="Cache" style=orthogonal color=#fb7185
  connect #orders -> #kafka label="Events" style=orthogonal color=#f472b6 dashed=true
  connect #orders -> #pg label="SQL" style=orthogonal color=#38bdf8
}
"#,
    },
    TemplateDef {
        id: "release-poster",
        category: "social",
        size: "1280x720",
        description: "Product release announcement poster with feature grid, upgrade stepper, install command, and QR code",
        source: r#"theme "linear"

artboard "Release Poster — Kadro v1.8" size=1280x720 pad=46 gap=22 backdrop=radial_glow {
  row justify=between align=center {
    col gap=6 {
      badge "RELEASE v1.8 • PURE RUST" icon="sparkles" color=#a5b4fc
      text "Ship Pixel-Verified Diagrams at 60 FPS" size=36 weight=700
      text "Zero Chromium · Zero Node · Deterministic Layout, Visual Lint & Browser WASM" size=15 color=$muted
    }
    qr "https://sinfinal.github.io/kadro/" size=96 label="Try Playground"
  }

  grid cols=3 gap=16 {
    card pad=18 gap=8 border=#6366f1 accent_bar=#6366f1 shadow=md {
      row justify=between align=center {
        text "Canonical Formatter" size=17 weight=700
        icon "code" size=18 color=#818cf8
      }
      text "Format .kdr files deterministically in Git & CI with kadro fmt --check while keeping comments intact." size=13 color=$muted
    }
    card pad=18 gap=8 border=#10b981 accent_bar=#10b981 shadow=md {
      row justify=between align=center {
        text "Multi-Theme Sheets" size=17 weight=700
        icon "palette" size=18 color=#34d399
      }
      text "Preview any scene side-by-side across Obsidian, Paper, Blueprint & Sketch in 1 command via kadro themes." size=13 color=$muted
    }
    card pad=18 gap=8 border=#38bdf8 accent_bar=#38bdf8 shadow=md {
      row justify=between align=center {
        text "WASM Playground 2.0" size=17 weight=700
        icon "cpu" size=18 color=#38bdf8
      }
      text "In-browser Rust semantic diff, Graphviz DOT & Mermaid import, and 1-click Presenter HTML exports." size=13 color=$muted
    }
  }

  steps dir=horizontal active=4 color=#818cf8 items=[
    { title: "Install", desc: "1-line verified binary" },
    { title: "Design", desc: "20 built-in templates" },
    { title: "Verify", desc: "12 WCAG & layout rules" },
    { title: "Publish", desc: "SVG, PNG, PDF & TSX" },
  ]

  code lang="bash" title="Upgrade or Try in 10 Seconds" line_numbers=false {
    """
curl -fsSL https://raw.githubusercontent.com/Sinfinal/kadro/main/scripts/install.sh | sh
kadro doctor && kadro themes roadmap.kdr --themes obsidian,paper,blueprint,sketch --png grid.png
"""
  }
}
"#,
    },
];

pub fn find_template(id: &str) -> Option<&'static TemplateDef> {
    let key = id.trim().to_ascii_lowercase();
    TEMPLATES.iter().find(|t| t.id == key)
}
