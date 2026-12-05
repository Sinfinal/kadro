//! Zero-dependency shell completion generator (`kadro completions bash|zsh|fish|powershell`).

use kadro_core::{TEMPLATES, Theme};

const SUBCOMMANDS: &[&str] = &[
    "render",
    "eval",
    "fmt",
    "themes",
    "og",
    "chart",
    "md",
    "watch",
    "batch",
    "lint",
    "inspect",
    "diff",
    "serve",
    "mcp",
    "import",
    "init",
    "catalog",
    "spec",
    "doctor",
    "bench",
    "completions",
    "brand",
];

/// Generate shell tab-completion scripts dynamically from Kadro's live commands, themes, and templates.
pub fn generate_completions(shell: &str) -> Result<String, String> {
    let cmds = SUBCOMMANDS.join(" ");
    let themes: Vec<String> = Theme::all().into_iter().map(|t| t.name).collect();
    let themes_str = themes.join(" ");
    let tpls: Vec<&str> = TEMPLATES.iter().map(|t| t.id).collect();
    let tpls_str = tpls.join(" ");

    match shell.trim().to_ascii_lowercase().as_str() {
        "bash" => Ok(format!(
            r#"# Kadro bash completion — eval "$(kadro completions bash)"
_kadro_completions() {{
  local cur prev subcmd
  cur="${{COMP_WORDS[COMP_CWORD]}}"
  prev="${{COMP_WORDS[COMP_CWORD-1]}}"
  subcmd="${{COMP_WORDS[1]}}"

  if [[ $COMP_CWORD -eq 1 ]]; then
    COMPREPLY=( $(compgen -W "{cmds}" -- "$cur") )
    return 0
  fi

  case "$prev" in
    --theme|--themes|--base)
      COMPREPLY=( $(compgen -W "{themes_str} all dark light" -- "$cur") )
      return 0
      ;;
    --from)
      COMPREPLY=( $(compgen -W "auto mermaid dot" -- "$cur") )
      return 0
      ;;
    -t|--type)
      COMPREPLY=( $(compgen -W "bar hbar line area donut spark radar heatmap" -- "$cur") )
      return 0
      ;;
  esac

  case "$subcmd" in
    init)
      COMPREPLY=( $(compgen -W "{tpls_str}" -- "$cur") )
      return 0
      ;;
    catalog)
      COMPREPLY=( $(compgen -W "templates themes icons" -- "$cur") )
      return 0
      ;;
    completions)
      COMPREPLY=( $(compgen -W "bash zsh fish powershell" -- "$cur") )
      return 0
      ;;
  esac
}}
complete -o default -F _kadro_completions kadro
"#
        )),
        "zsh" => Ok(format!(
            r#"#compdef kadro
# Kadro zsh completion — eval "$(kadro completions zsh)"
_kadro() {{
  local -a subcmds themes templates
  subcmds=({cmds})
  themes=({themes_str} all dark light)
  templates=({tpls_str})

  if (( CURRENT == 2 )); then
    _describe 'command' subcmds
    return
  fi

  case "$words[2]" in
    init) _describe 'template' templates ;;
    catalog) _values 'kind' templates themes icons ;;
    completions) _values 'shell' bash zsh fish powershell ;;
    *)
      if [[ "$words[CURRENT-1]" == "--theme" || "$words[CURRENT-1]" == "--themes" || "$words[CURRENT-1]" == "--base" ]]; then
        _describe 'theme' themes
      else
        _files
      fi
      ;;
  esac
}}
compdef _kadro kadro
"#
        )),
        "fish" => {
            let mut out = String::from(
                "# Kadro fish completion — kadro completions fish | source\ncomplete -c kadro -f\n",
            );
            for cmd in SUBCOMMANDS {
                out.push_str(&format!(
                    "complete -c kadro -n '__fish_use_subcommand' -a '{cmd}'\n"
                ));
            }
            for t in &tpls {
                out.push_str(&format!(
                    "complete -c kadro -n '__fish_seen_subcommand_from init' -a '{t}'\n"
                ));
            }
            for th in &themes {
                out.push_str(&format!("complete -c kadro -l theme -a '{th}'\n"));
            }
            out.push_str(
                "complete -c kadro -n '__fish_seen_subcommand_from catalog' -a 'templates themes icons'\n",
            );
            out.push_str(
                "complete -c kadro -n '__fish_seen_subcommand_from completions' -a 'bash zsh fish powershell'\n",
            );
            Ok(out)
        }
        "powershell" | "pwsh" => Ok(format!(
            r#"# Kadro PowerShell completion — kadro completions powershell | Out-String | Invoke-Expression
Register-ArgumentCompleter -Native -CommandName kadro -ScriptBlock {{
  param($wordToComplete, $commandAst, $cursorPosition)
  $tokens = $commandAst.ToString().Split(' ', [System.StringSplitOptions]::RemoveEmptyEntries)
  $subcmds = @({ps_cmds})
  $themes = @({ps_themes}, 'all', 'dark', 'light')
  $templates = @({ps_tpls})
  $list = if ($tokens.Count -le 1 -or ($tokens.Count -eq 2 -and $wordToComplete -ne '')) {{
    $subcmds
  }} elseif ($tokens[1] -eq 'init') {{
    $templates
  }} elseif ($tokens[1] -eq 'catalog') {{
    @('templates', 'themes', 'icons')
  }} elseif ($tokens[1] -eq 'completions') {{
    @('bash', 'zsh', 'fish', 'powershell')
  }} elseif ($tokens[-1] -eq '--theme' -or $tokens[-1] -eq '--themes' -or $tokens[-1] -eq '--base') {{
    $themes
  }} else {{
    @()
  }}
  $list | Where-Object {{ $_ -like "$wordToComplete*" }} | ForEach-Object {{
    [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
  }}
}}
"#,
            ps_cmds = SUBCOMMANDS
                .iter()
                .map(|s| format!("'{s}'"))
                .collect::<Vec<_>>()
                .join(", "),
            ps_themes = themes
                .iter()
                .map(|s| format!("'{s}'"))
                .collect::<Vec<_>>()
                .join(", "),
            ps_tpls = tpls
                .iter()
                .map(|s| format!("'{s}'"))
                .collect::<Vec<_>>()
                .join(", "),
        )),
        other => Err(format!(
            "Unsupported shell `{other}` (expected: bash, zsh, fish, powershell)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_completions_for_all_four_shells() {
        for sh in ["bash", "zsh", "fish", "powershell"] {
            let script = generate_completions(sh).unwrap();
            assert!(script.contains("kadro"));
            assert!(script.contains("incident-postmortem"));
            assert!(script.contains("blueprint"));
        }
        assert!(generate_completions("unknown_shell").is_err());
    }
}
