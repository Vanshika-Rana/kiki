#[derive(Debug, Clone, PartialEq)]

pub struct Diagnostic {
    pub code: Option<String>,
    pub message: String,
    pub location: String,
}

pub fn parse(output: &str) -> Vec<Diagnostic> {
    output.lines().filter_map(parse_line).collect()
}
fn parse_line(line: &str) -> Option<Diagnostic> {
    let (location, rest) = line.split_once(": error")?;

    let (code, message) = if let Some(after) = rest.strip_prefix('[') {
        let (code, message) = after.split_once("]: ")?;
        (Some(code.to_string()), message)
    } else {
        (None, rest.strip_prefix(": ")?)
    };

    Some(Diagnostic {
        code,
        message: message.to_string(),
        location: location.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_an_error_with_a_code() {
        let text = "src/main.rs:4:20: error[E0382]: borrow of moved value: `s`";
        let found = parse(text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code.as_deref(), Some("E0382"));
        assert_eq!(found[0].location, "src/main.rs:4:20");
    }

    #[test]
    fn finds_an_error_without_a_code() {
        let found = parse("src/main.rs:2:5: error: expected `;`, found `}`");
        assert_eq!(found[0].code, None);
        assert_eq!(found[0].message, "expected `;`, found `}`");
    }

    #[test]
    fn ignores_warnings_and_summary_lines() {
        let text = "src/main.rs:1:1: warning: unused variable: `x`\nerror: could not compile `play` (bin \"play\") due to 1 previous error";
        assert!(parse(text).is_empty());
    }
}
