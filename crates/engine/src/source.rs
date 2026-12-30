use std::collections::BTreeMap;

pub struct Source {
    pub lines: BTreeMap<&'static str, usize>,
    pub code: Vec<String>,
}

impl Source {
    /// Resolve stable sites against the same file compiled into the engine.
    /// Line numbers are one-based, relative to the visible excerpt.
    pub fn parse(raw: &'static str) -> Result<Self, String> {
        let mut visible = !raw.lines().any(|s| s.trim() == "// @code");
        let mut hidden = false;
        let mut lines = BTreeMap::new();
        let mut code = Vec::new();
        let mut indent = usize::MAX;
        for line in raw.lines() {
            match line.trim() {
                "// @code" => {
                    visible = true;
                    continue;
                }
                "// @end" => {
                    visible = false;
                    continue;
                }
                "// @hide" => {
                    hidden = true;
                    continue;
                }
                "// @show" => {
                    hidden = false;
                    continue;
                }
                _ if !visible || hidden => continue,
                _ => {}
            }
            let text = if let Some((src, tag)) = line.rsplit_once("// @") {
                let tag = tag.trim();
                // rustfmt moves trailing comments on opening braces to their own line.
                let standalone = src.trim().is_empty();
                let line_number = code.len() + usize::from(!standalone);
                if tag.is_empty() || line_number == 0 || lines.insert(tag, line_number).is_some() {
                    return Err(format!("Mốc mã nguồn không hợp lệ: {tag}"));
                }
                if standalone {
                    continue;
                }
                src.trim_end()
            } else {
                line.trim_end()
            };
            if !text.is_empty() {
                indent = indent.min(text.len() - text.trim_start().len());
            }
            code.push(text);
        }
        if hidden || lines.is_empty() {
            return Err("Đoạn mã thiếu mốc hiển thị.".into());
        }
        Ok(Self {
            lines,
            code: code
                .into_iter()
                .map(|s| s.get(indent..).unwrap_or_default().to_string())
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skips_probes_and_tracks_blank_lines() {
        let src=Source::parse("setup\n// @code\n    if ok { // @begin\n    // @hide\n    probe();\n    // @show\n\n        run(); // @run\n    }\n// @end").unwrap();
        assert_eq!(src.code, ["if ok {", "", "    run();", "}"]);
        assert_eq!(src.lines["run"], 3);
        let brace = Source::parse("loop {\n    // @repeat\n}").unwrap();
        assert_eq!(brace.lines["repeat"], 1);
        assert_eq!(brace.code, ["loop {", "}"]);
        assert!(Source::parse("a // @s\nb // @s").is_err());
    }
}
