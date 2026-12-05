use kadro_core::*;

/// Parsed tabular or structured chart dataset loaded from CSV or JSON.
pub struct ParsedChartData {
    pub labels: Vec<String>,
    pub series: Vec<(String, Vec<f64>)>,
}

/// Parse CSV or JSON text into chart labels and one or more numeric series.
pub fn parse_chart_data(raw: &str, is_json: bool) -> Result<ParsedChartData> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(KadroError::Other("Chart data input is empty".into()));
    }
    if is_json || trimmed.starts_with('{') || trimmed.starts_with('[') {
        parse_json_chart_data(trimmed)
    } else {
        parse_csv_chart_data(trimmed)
    }
}

fn parse_json_chart_data(raw: &str) -> Result<ParsedChartData> {
    let val: serde_json::Value = serde_json::from_str(raw)?;
    match val {
        serde_json::Value::Object(map) => {
            let labels: Vec<String> = map
                .get("labels")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .map(|x| {
                            x.as_str()
                                .map(ToString::to_string)
                                .unwrap_or_else(|| x.to_string())
                        })
                        .collect()
                })
                .unwrap_or_default();

            let mut series = Vec::new();
            if let Some(arr) = map.get("series").and_then(|v| v.as_array()) {
                for (i, item) in arr.iter().enumerate() {
                    let name = item
                        .get("name")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string)
                        .unwrap_or_else(|| format!("Series {}", i + 1));
                    let vals: Vec<f64> = item
                        .get("values")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_f64()).collect())
                        .unwrap_or_default();
                    if !vals.is_empty() {
                        series.push((name, vals));
                    }
                }
            } else if let Some(arr) = map
                .get("values")
                .or_else(|| map.get("data"))
                .and_then(|v| v.as_array())
            {
                let vals: Vec<f64> = arr.iter().filter_map(|x| x.as_f64()).collect();
                if !vals.is_empty() {
                    series.push(("Value".to_string(), vals));
                }
            }

            if series.is_empty() {
                return Err(KadroError::Other(
                    "JSON chart object needs `values: [...]` or `series: [{name, values}]`".into(),
                ));
            }
            let labels = if labels.is_empty() {
                (1..=series[0].1.len()).map(|i| format!("#{i}")).collect()
            } else {
                labels
            };
            Ok(ParsedChartData { labels, series })
        }
        serde_json::Value::Array(rows) => {
            if rows.is_empty() {
                return Err(KadroError::Other("JSON array is empty".into()));
            }
            let first = rows[0]
                .as_object()
                .ok_or_else(|| KadroError::Other("Expected array of JSON objects".into()))?;
            let label_key = first
                .iter()
                .find(|(_, v)| v.is_string())
                .map(|(k, _)| k.clone())
                .unwrap_or_else(|| first.keys().next().cloned().unwrap_or_default());
            let num_keys: Vec<String> = first
                .iter()
                .filter(|(k, v)| *k != &label_key && v.as_f64().is_some())
                .map(|(k, _)| k.clone())
                .collect();
            if num_keys.is_empty() {
                return Err(KadroError::Other(
                    "JSON array objects contain no numeric columns".into(),
                ));
            }

            let mut labels = Vec::with_capacity(rows.len());
            let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(rows.len()); num_keys.len()];
            for (idx, row) in rows.iter().enumerate() {
                let lbl = row
                    .get(&label_key)
                    .map(|v| {
                        v.as_str()
                            .map(ToString::to_string)
                            .unwrap_or_else(|| v.to_string())
                    })
                    .unwrap_or_else(|| format!("#{idx}"));
                labels.push(lbl);
                for (ci, k) in num_keys.iter().enumerate() {
                    cols[ci].push(row.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0));
                }
            }
            let series = num_keys.into_iter().zip(cols).collect();
            Ok(ParsedChartData { labels, series })
        }
        _ => Err(KadroError::Other(
            "Expected JSON object or array of objects for chart data".into(),
        )),
    }
}

fn parse_csv_chart_data(raw: &str) -> Result<ParsedChartData> {
    let mut rows: Vec<Vec<String>> = raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(split_csv_line)
        .filter(|r| r.len() >= 2)
        .collect();
    if rows.is_empty() {
        return Err(KadroError::Other(
            "CSV needs at least 2 columns (`label,value[,series2,...]`)".into(),
        ));
    }

    // Detect whether first row is a header (column 2 is non-numeric)
    let first_is_header = rows[0][1].trim().parse::<f64>().is_err();
    let headers: Vec<String> = if first_is_header {
        let h = rows.remove(0);
        h[1..].to_vec()
    } else {
        (1..rows[0].len()).map(|i| format!("Series {i}")).collect()
    };

    if rows.is_empty() {
        return Err(KadroError::Other(
            "CSV contains header only and no data rows".into(),
        ));
    }

    let ncols = headers.len();
    let mut labels = Vec::with_capacity(rows.len());
    let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(rows.len()); ncols];

    for row in rows {
        labels.push(row[0].clone());
        for (ci, col) in cols.iter_mut().enumerate() {
            let val = row
                .get(ci + 1)
                .and_then(|s| s.trim().parse::<f64>().ok())
                .unwrap_or(0.0);
            col.push(val);
        }
    }

    let series = headers.into_iter().zip(cols).collect();
    Ok(ParsedChartData { labels, series })
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == ',' && !in_quotes {
            out.push(std::mem::take(&mut cur).trim().to_string());
        } else {
            cur.push(ch);
        }
    }
    out.push(cur.trim().to_string());
    out
}

/// Synthesize a crisp themed `.kdr` chart card from parsed tabular CSV/JSON data.
#[allow(clippy::too_many_arguments)]
pub fn generate_chart_kdr(
    data: &ParsedChartData,
    chart_type: &str,
    title: &str,
    subtitle: Option<&str>,
    unit: Option<&str>,
    theme: &str,
    size: &str,
) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let th = Theme::by_name(theme);
    let badge_bg = th.accent.with_alpha(0.16).over(th.canvas_bg);
    let badge_col = th.accent.ensure_contrast(badge_bg, 5.0).to_hex();

    let mut out = format!("theme \"{}\"\n\n", esc(theme));
    out.push_str(&format!(
        "artboard \"{}\" size={size} pad=44 gap=20 backdrop=dots {{\n",
        esc(title)
    ));
    out.push_str("  row justify=between align=center {\n");
    out.push_str("    col gap=6 {\n");
    out.push_str(&format!(
        "      text \"{}\" size=28 weight=700\n",
        esc(title)
    ));
    if let Some(sub) = subtitle {
        out.push_str(&format!(
            "      text \"{}\" size=14 color=$muted\n",
            esc(sub)
        ));
    }
    out.push_str("    }\n");
    out.push_str(&format!(
        "    badge \"{} • {} pts\" icon=\"bar-chart\" color={badge_col}\n",
        chart_type.to_ascii_uppercase(),
        data.labels.len()
    ));
    out.push_str("  }\n\n");

    let labels_lit: Vec<String> = data
        .labels
        .iter()
        .map(|l| format!("\"{}\"", esc(l)))
        .collect();
    out.push_str("  card pad=24 grow=1 shadow=md {\n");
    out.push_str(&format!(
        "    chart type={} grow=1 labels=[{}]",
        chart_type.to_ascii_lowercase(),
        labels_lit.join(", ")
    ));
    if let Some(u) = unit {
        out.push_str(&format!(" unit=\"{}\"", esc(u)));
    }
    if data.series.len() == 1 {
        let vals: Vec<String> = data.series[0].1.iter().map(|v| format!("{v}")).collect();
        out.push_str(&format!(" values=[{}]", vals.join(", ")));
    } else {
        out.push_str(" show_legend=true series=[");
        let ser_parts: Vec<String> = data
            .series
            .iter()
            .map(|(name, vals)| {
                let vs: Vec<String> = vals.iter().map(|v| format!("{v}")).collect();
                format!("{{ name: \"{}\", values: [{}] }}", esc(name), vs.join(", "))
            })
            .collect();
        out.push_str(&ser_parts.join(", "));
        out.push(']');
    }
    out.push_str("\n  }\n}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_csv_and_json_multi_series_chart_data() {
        let csv =
            "Engine,ColdStart,WarmRender\nKadro,114,2.5\nPlaywright,1450,420\nPuppeteer,1620,480\n";
        let d = parse_chart_data(csv, false).unwrap();
        assert_eq!(d.labels, vec!["Kadro", "Playwright", "Puppeteer"]);
        assert_eq!(d.series.len(), 2);
        assert_eq!(d.series[0].0, "ColdStart");
        assert_eq!(d.series[1].1[0], 2.5);

        let js = r#"[{"quarter":"Q1","rev":42},{"quarter":"Q2","rev":88}]"#;
        let d2 = parse_chart_data(js, true).unwrap();
        assert_eq!(d2.labels, vec!["Q1", "Q2"]);
        assert_eq!(d2.series[0].1, vec![42.0, 88.0]);
    }
}
