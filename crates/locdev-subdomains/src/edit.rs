//! Small edits to the project's own files, each only when the place is
//! certain; otherwise the user gets the lines to add.

fn newline(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

fn insert_line(text: &str, at: usize, line: &str) -> String {
    format!("{}{line}{}{}", &text[..at], newline(text), &text[at..])
}

/// Byte offset of each line, with the line.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n').map(move |line| {
        let start = at;
        at += line.len();
        (start, line.trim_end())
    })
}

/// Before the first `import` (or `require`) of a Node.js entry file.
pub fn node_import(text: &str, from: &str) -> Option<String> {
    let esm = lines(text).find(|(_, l)| l.starts_with("import ") || l.starts_with("import\""));
    if let Some((at, _)) = esm {
        return Some(insert_line(text, at, &format!("import \"{from}\";")));
    }
    let (at, _) = lines(text).find(|(_, l)| {
        ["const ", "var ", "let ", "require("]
            .iter()
            .any(|s| l.starts_with(s))
            && l.contains("require(")
    })?;
    Some(insert_line(text, at, &format!("require(\"{from}\");")))
}

/// Balanced `(…)` starting at `open`: the offset after its `)`. Gives up on
/// strings, where brackets don't count.
fn close(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0;
    let mut quote = None;
    let mut escaped = false;
    for (i, c) in text[open..].char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' | '`' => quote = Some(c),
            // A comment may hold an apostrophe: not worth guessing.
            '#' => return None,
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// `app = Flask(…)` / `app = FastAPI(…)`: the line after it, `line` with `{}`
/// as the variable, and the import on top.
pub fn python_app(text: &str, class: &str, import: &str, line: &str) -> Option<String> {
    let mut text = text.to_string();
    if !text.ends_with('\n') {
        text.push_str(newline(&text));
    }
    let text = text.as_str();
    let call = format!(" = {class}(");
    let mut found =
        lines(text).filter(|(_, l)| !l.trim_start().starts_with('#') && l.contains(&call));
    let (start, statement) = found.next()?;
    if found.next().is_some() {
        return None;
    }
    let indent = &statement[..statement.len() - statement.trim_start().len()];
    let name = statement.trim_start().split(&call).next()?;
    // `app: Flask = Flask(…)` is fine; anything fancier isn't.
    let name = name.split(':').next()?.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let end = close(text, start + statement.find(&call)? + call.len() - 1)?;
    let next = end + text[end..].find('\n')? + 1;
    if !text[end..next].trim().is_empty() {
        return None;
    }
    let line = format!("{indent}{}", line.replace("{}", name));
    let out = insert_line(text, next, &line);
    python_import(&out, import)
}

fn python_import(text: &str, import: &str) -> Option<String> {
    let (at, _) = lines(text).find(|(_, l)| {
        (l.starts_with("import ") || l.starts_with("from ")) && !l.starts_with("from __future__")
    })?;
    Some(insert_line(text, at, import))
}

/// Django's `wsgi.py`/`asgi.py`: wraps `application`.
pub fn django(text: &str, class: &str) -> Option<String> {
    let line = format!(
        "application = get_{}_application()",
        class.to_ascii_lowercase()
    );
    let (at, _) = lines(text).find(|(_, l)| *l == line)?;
    let call = format!("get_{}_application()", class.to_ascii_lowercase());
    let wrapped = format!("application = {class}({call})");
    let out = format!("{}{wrapped}{}", &text[..at], &text[at + line.len()..]);
    python_import(&out, &format!("from subdomains import {class}"))
}

/// After `<?php` and `declare(…);` of a front controller.
pub fn php(text: &str, from: &str) -> Option<String> {
    if !text.starts_with("<?php") {
        return None;
    }
    let first = text.find('\n')? + 1;
    if text[..first].trim_end() != "<?php" {
        return None;
    }
    let declare = lines(text).find(|(_, l)| l.starts_with("declare("));
    let at = match declare {
        Some((at, line)) if line.ends_with(';') => {
            (at + line.len() + newline(text).len()).min(text.len())
        }
        Some(_) => return None,
        // `namespace` has to come before any other statement.
        None if lines(text).any(|(_, l)| l.starts_with("namespace ")) => return None,
        None => first,
    };
    let eol = newline(text);
    Some(insert_line(
        text,
        at,
        &format!("{eol}require __DIR__ . '{from}';"),
    ))
}

/// `history: createWebHistory(…)` of a Vue Router, wrapped.
pub fn vue(text: &str, folder: &str) -> Option<String> {
    let key = "history: createWebHistory(";
    if text.matches(key).count() != 1 {
        return None;
    }
    let start = text.find(key)? + "history: ".len();
    let end = close(text, start + "createWebHistory".len())?;
    let out = format!(
        "{}subdomains({}, rules){}",
        &text[..start],
        &text[start..end],
        &text[end..]
    );
    let (at, _) = lines(&out).find(|(_, l)| l.starts_with("import "))?;
    let out = insert_line(
        &out,
        at,
        &format!("import {{ subdomains }} from \"{folder}/vue.mjs\";"),
    );
    Some(insert_line(
        &out,
        at,
        &format!("import rules from \"{folder}/config.json\";"),
    ))
}
