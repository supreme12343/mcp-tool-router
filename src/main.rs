//! MCP-inspired (not MCP-compliant) tool router: original, std-only demo.
//! A registry describes tools; intent scoring picks one; execution is traced
//! in a simple JSON-ish envelope invented for this exercise.

use std::env;

#[derive(Clone, Debug)]
struct Tool {
    name: &'static str,
    description: &'static str,
    keywords: &'static [&'static str],
}

fn registry() -> Vec<Tool> {
    vec![
        Tool { name: "calculator", description: "evaluate arithmetic like (12+3)*4",
               keywords: &["calculate", "compute", "math", "+", "*", "/", "plus", "times"] },
        Tool { name: "unit_convert", description: "convert km/mi, kg/lb, c/f",
               keywords: &["convert", "km", "miles", "kg", "lb", "celsius", "fahrenheit", "to"] },
        Tool { name: "text_stats", description: "count words/chars/sentences in text",
               keywords: &["count", "words", "characters", "text", "stats", "how long"] },
        Tool { name: "date_diff", description: "days between two YYYY-MM-DD dates",
               keywords: &["days between", "date", "until", "from", "difference"] },
    ]
}

/// Score = keyword hits (multi-word keywords weigh more) + shape bonuses.
fn score(tool: &Tool, request: &str) -> i32 {
    let lower = request.to_lowercase();
    let mut s = 0;
    for kw in tool.keywords {
        if lower.contains(kw) {
            s += if kw.contains(' ') { 3 } else { 2 };
        }
    }
    // Shape heuristics: dates look like dates, expressions look like math.
    match tool.name {
        "date_diff" if extract_dates(request).len() >= 2 => s += 6,
        "calculator" if request.chars().any(|c| c.is_ascii_digit())
            && request.chars().any(|c| "+*/".contains(c)) => s += 4,
        "unit_convert" if ["km", "kg", "mi", "lb"].iter().any(|u| lower.contains(u)) => s += 3,
        _ => {}
    }
    s
}

fn route(request: &str) -> Vec<(Tool, i32)> {
    let mut scored: Vec<(Tool, i32)> =
        registry().into_iter().map(|t| { let s = score(&t, request); (t, s) }).collect();
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.name.cmp(b.0.name)));
    scored
}

// ---- calculator: recursive-descent parser for + - * / ( ) and unary - ----
struct Parser<'a> { chars: Vec<char>, pos: usize, _src: &'a str }
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }
    fn bump(&mut self) -> Option<char> { let c = self.peek(); if c.is_some() { self.pos += 1; } c }
    fn skip_ws(&mut self) { while self.peek() == Some(' ') { self.pos += 1; } }
    fn expr(&mut self) -> Result<f64, String> {
        let mut v = self.term()?;
        loop { self.skip_ws(); match self.peek() {
            Some('+') => { self.bump(); v += self.term()?; }
            Some('-') => { self.bump(); v -= self.term()?; }
            _ => return Ok(v),
        } }
    }
    fn term(&mut self) -> Result<f64, String> {
        let mut v = self.factor()?;
        loop { self.skip_ws(); match self.peek() {
            Some('*') => { self.bump(); v *= self.factor()?; }
            Some('/') => { self.bump(); let d = self.factor()?;
                if d == 0.0 { return Err("division by zero".into()); } v /= d; }
            _ => return Ok(v),
        } }
    }
    fn factor(&mut self) -> Result<f64, String> {
        self.skip_ws();
        match self.bump() {
            Some('-') => Ok(-self.factor()?),
            Some('(') => { let v = self.expr()?; self.skip_ws();
                if self.bump() != Some(')') { return Err("expected )".into()); } Ok(v) }
            Some(c) if c.is_ascii_digit() || c == '.' => {
                let mut text = c.to_string();
                while matches!(self.peek(), Some(d) if d.is_ascii_digit() || d == '.') {
                    text.push(self.bump().unwrap());
                }
                text.parse().map_err(|_| format!("bad number {text}"))
            }
            other => Err(format!("unexpected {other:?}")),
        }
    }
}

fn eval_expr(src: &str) -> Result<f64, String> {
    // Keep only arithmetic characters so "calculate (12+3)*4" works.
    let cleaned: String = src.chars()
        .filter(|c| c.is_ascii_digit() || ".+-*/() ".contains(*c)).collect();
    if cleaned.trim().is_empty() { return Err("no expression found".into()); }
    let mut p = Parser { chars: cleaned.chars().collect(), pos: 0, _src: src };
    let v = p.expr()?; p.skip_ws();
    if p.pos != p.chars.len() { return Err("trailing characters in expression".into()); }
    Ok(v)
}

// ---- unit conversion ----
fn first_number(s: &str) -> Option<f64> {
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' || (c == '-' && cur.is_empty()) { cur.push(c); }
        else if !cur.is_empty() { break; }
    }
    cur.parse().ok()
}

fn convert(request: &str) -> Result<String, String> {
    let lower = request.to_lowercase();
    let v = first_number(&lower).ok_or("no number to convert")?;
    let (out, unit) = if lower.contains("km") && (lower.contains("mi") || lower.contains("mile")) {
        (v * 0.621_371, "mi")
    } else if (lower.contains("mi") || lower.contains("mile")) && lower.contains("km") {
        (v / 0.621_371, "km")
    } else if lower.contains("kg") { (v * 2.204_62, "lb") }
    else if lower.contains("lb") { (v / 2.204_62, "kg") }
    else if lower.contains("celsius") || lower.contains(" c ") || lower.ends_with(" c") {
        (v * 9.0 / 5.0 + 32.0, "F")
    } else if lower.contains("fahrenheit") || lower.contains(" f") {
        ((v - 32.0) * 5.0 / 9.0, "C")
    } else { return Err("unknown unit pair (try km/mi, kg/lb, C/F)".into()); };
    Ok(format!("{v} -> {out:.4} {unit}"))
}

// ---- text stats ----
fn text_stats(request: &str) -> String {
    // Analyse text after ':' if present, else the whole request.
    let text = request.split_once(':').map(|(_, t)| t.trim()).unwrap_or(request);
    let words = text.split_whitespace().count();
    let sentences = text.chars().filter(|c| ".!?".contains(*c)).count();
    let avg = if words > 0 {
        text.split_whitespace().map(|w| w.chars().count()).sum::<usize>() as f64 / words as f64
    } else { 0.0 };
    format!("words={words} chars={} sentences={sentences} avg_word_len={avg:.2}",
            text.chars().count())
}

// ---- date diff (Howard Hinnant's days-from-civil algorithm, re-derived) ----
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn extract_dates(s: &str) -> Vec<(i64, i64, i64)> {
    let bytes: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    for w in bytes.windows(10) {
        if w[4] == '-' && w[7] == '-'
            && w.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
            let t: String = w.iter().collect();
            let p: Vec<i64> = t.split('-').filter_map(|x| x.parse().ok()).collect();
            if p.len() == 3 && (1..=12).contains(&p[1]) && (1..=31).contains(&p[2]) {
                out.push((p[0], p[1], p[2]));
            }
        }
    }
    out
}

fn date_diff(request: &str) -> Result<String, String> {
    let dates = extract_dates(request);
    if dates.len() < 2 { return Err("need two YYYY-MM-DD dates".into()); }
    let a = days_from_civil(dates[0].0, dates[0].1, dates[0].2);
    let b = days_from_civil(dates[1].0, dates[1].1, dates[1].2);
    Ok(format!("{} days (signed {})", (b - a).abs(), b - a))
}

fn execute(tool: &str, request: &str) -> Result<String, String> {
    match tool {
        "calculator" => eval_expr(request).map(|v| format!("{v}")),
        "unit_convert" => convert(request),
        "text_stats" => Ok(text_stats(request)),
        "date_diff" => date_diff(request),
        _ => Err(format!("unknown tool {tool}")),
    }
}

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

fn handle(request: &str) {
    let ranked = route(request);
    println!("request: {request}");
    print!("trace:   scores");
    for (t, s) in &ranked { print!(" {}={}", t.name, s); }
    println!();
    let (tool, best) = &ranked[0];
    if *best <= 0 {
        println!("trace:   no tool matched; available:");
        for t in registry() { println!("  - {}: {}", t.name, t.description); }
        return;
    }
    // JSON-ish envelope (original demo format, not any protocol's wire format).
    println!("trace:   {{\"call\":{{\"tool\":\"{}\",\"input\":\"{}\"}}}}",
             tool.name, esc(request));
    match execute(tool.name, request) {
        Ok(result) => println!("result:  {{\"tool\":\"{}\",\"ok\":true,\"output\":\"{}\"}}\n",
                               tool.name, esc(&result)),
        Err(e) => println!("result:  {{\"tool\":\"{}\",\"ok\":false,\"error\":\"{}\"}}\n",
                           tool.name, esc(&e)),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    println!("== MCP-inspired tool router (original demo, not MCP-compliant) ==");
    if args.is_empty() {
        for demo in [
            "calculate (12 + 3) * 4",
            "convert 10 km to miles",
            "count words in text: the quick brown fox jumps",
            "how many days between 2026-12-31 and 2027-01-15",
            "convert 100 celsius to fahrenheit",
        ] { handle(demo); }
    } else {
        handle(&args.join(" "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calculator_precedence_and_parens() {
        assert_eq!(eval_expr("calculate 2+3*4").unwrap(), 14.0);
        assert_eq!(eval_expr("(2+3)*4").unwrap(), 20.0);
        assert!(eval_expr("1/0").is_err());
    }
    #[test]
    fn routing_picks_expected_tools() {
        assert_eq!(route("convert 5 kg to lb")[0].0.name, "unit_convert");
        assert_eq!(route("days between 2026-01-01 and 2026-01-31")[0].0.name, "date_diff");
        assert_eq!(route("calculate 9*9")[0].0.name, "calculator");
    }
    #[test]
    fn date_diff_known_span() {
        // 2026 is not a leap year: Jan 1 -> next Jan 1 is 365 days.
        assert!(date_diff("2026-01-01 to 2027-01-01").unwrap().contains("365"));
        assert!(convert("convert 0 celsius to fahrenheit").unwrap().contains("32"));
    }
}
