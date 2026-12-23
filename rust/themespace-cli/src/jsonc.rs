//! Settings files people edit by hand: JSON with comments and trailing commas.
//! One top-level value is replaced in place, so everything else, down to the
//! spacing, stays as it was.
use themespace::Error;

use crate::files::Json;

type Result<T> = std::result::Result<T, Error>;

fn fail<T>() -> Result<T> {
    Err(Error(
        "That settings file isn't valid JSON, so it was left alone.".to_owned(),
    ))
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn byte(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    /// Whether this comes next, and if so moves past it.
    fn take(&mut self, wanted: &str) -> bool {
        let found = self.text[self.at..].starts_with(wanted);
        if found {
            self.at += wanted.len();
        }
        found
    }

    fn expect(&mut self, wanted: &str) -> Result<()> {
        if self.take(wanted) { Ok(()) } else { fail() }
    }

    fn space(&mut self) -> Result<()> {
        loop {
            let rest = &self.text[self.at..];
            if rest.starts_with([' ', '\t', '\n', '\r', '\u{feff}']) {
                self.at += rest.chars().next().map_or(0, char::len_utf8);
            } else if rest.starts_with("//") {
                self.at += rest.find('\n').unwrap_or(rest.len());
            } else if let Some(comment) = rest.strip_prefix("/*") {
                let Some(end) = comment.find("*/") else {
                    return fail();
                };
                self.at += end + 4;
            } else {
                return Ok(());
            }
        }
    }

    fn string(&mut self) -> Result<String> {
        let start = self.at;
        self.expect("\"")?;
        while self.byte() != Some(b'"') {
            if self.byte() == Some(b'\\') {
                self.at += 1;
            }
            if matches!(self.byte(), None | Some(b'\n')) {
                return fail();
            }
            self.at += 1;
        }
        self.at += 1;
        serde_json::from_str(&self.text[start..self.at]).or_else(|_| fail())
    }

    /// Moves past a value, checking it.
    fn value(&mut self) -> Result<()> {
        self.space()?;
        let close = match self.byte() {
            Some(b'"') => return self.string().map(drop),
            Some(b'{') => "}",
            Some(b'[') => "]",
            _ => {
                let rest = &self.text[self.at..];
                let word = |c: char| c.is_ascii_alphanumeric() || "+-.".contains(c);
                let end = rest.find(|c| !word(c)).unwrap_or(rest.len());
                self.at += end;
                return match serde_json::from_str::<serde_json::Value>(&rest[..end]) {
                    Ok(_) => Ok(()),
                    Err(_) => fail(),
                };
            }
        };
        self.at += 1;
        loop {
            self.space()?;
            if self.take(close) {
                return Ok(());
            }
            if close == "}" {
                self.string()?;
                self.space()?;
                self.expect(":")?;
            }
            self.value()?;
            self.space()?;
            if !self.take(",") && !self.text[self.at..].starts_with(close) {
                return fail();
            }
        }
    }
}

struct Member {
    key: String,
    /// Where it begins, with its name.
    first: usize,
    start: usize,
    end: usize,
}

/// Where the outer `{` is, and what's in it.
fn members(text: &str) -> Result<(usize, Vec<Member>)> {
    let mut r = Reader { text, at: 0 };
    r.space()?;
    let open = r.at;
    r.expect("{")?;
    let mut found = Vec::new();
    let mut comma = true;
    loop {
        r.space()?;
        if r.take("}") {
            break;
        }
        if !comma {
            return fail();
        }
        let first = r.at;
        let key = r.string()?;
        r.space()?;
        r.expect(":")?;
        r.space()?;
        let start = r.at;
        r.value()?;
        found.push(Member {
            key,
            first,
            start,
            end: r.at,
        });
        r.space()?;
        comma = r.take(",");
    }
    r.space()?;
    if r.at != text.len() {
        return fail();
    }
    Ok((open, found))
}

/// The spaces or tabs before the first key on a line of its own.
fn indent(text: &str) -> &str {
    text.split('\n')
        .skip(1)
        .find_map(|line| {
            let rest = line.trim_start_matches([' ', '\t']);
            let indent = &line[..line.len() - rest.len()];
            (rest.starts_with('"') && !indent.is_empty()).then_some(indent)
        })
        .unwrap_or("  ")
}

pub fn set(text: &str, values: &[(&str, Json)]) -> Result<String> {
    let blank = text.trim().is_empty();
    let mut out = if blank { "{}\n" } else { text }.to_owned();
    for (key, value) in values {
        let (open, found) = members(&out)?;
        let json = serde_json::to_string(value).expect("plain JSON");
        // With duplicates, the last one counts.
        if let Some(old) = found.iter().rfind(|m| m.key == *key) {
            out.replace_range(old.start..old.end, &json);
            continue;
        }
        let rest = &out[open + 1..];
        let blank = &rest[..rest.len() - rest.trim_start().len()];
        let mut added = format!("\n{}\"{key}\": {json}", indent(&out));
        if !found.is_empty() {
            added.push(',');
        } else if !blank.contains('\n') {
            added.push('\n');
        }
        out.insert_str(open + 1, &added);
    }
    members(&out)?;
    Ok(out)
}

/// Takes back what changed from `before` to `after`, in what the file is `now`. A
/// value someone changed since stays.
pub fn take_back(before: &str, after: &str, now: &str) -> Result<String> {
    let blank = before.trim().is_empty();
    let before = if blank { "{}" } else { before };
    let (old, new) = (members(before)?.1, members(after)?.1);
    let value = |text: &'_ str, list: &[Member], key: &str| {
        let member = list.iter().rfind(|m| m.key == key)?;
        Some(text[member.start..member.end].to_owned())
    };
    let mut out = now.to_owned();
    for Member { key, .. } in &new {
        let was = value(before, &old, key);
        let given = value(after, &new, key);
        let found = members(&out)?.1;
        if was == given || value(&out, &found, key) != given {
            continue;
        }
        let Some(at) = found.iter().rposition(|m| m.key == *key) else {
            continue;
        };
        let member = &found[at];
        if let Some(was) = was {
            out.replace_range(member.start..member.end, &was);
            continue;
        }
        // Without it, the commas around it are one too many.
        let range = match (at.checked_sub(1), found.get(at + 1)) {
            (_, Some(next)) => member.first..next.first,
            (Some(last), None) => found[last].end..member.end,
            (None, None) => member.first..member.end,
        };
        out.replace_range(range, "");
    }
    members(&out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::map;

    #[test]
    fn taking_back_leaves_what_someone_added_since() {
        let theme = |text: &str| set(text, &[("theme", "hub".into()), ("follow", true.into())]);
        for before in ["", "{}", "{ \"a\": 1, // one\n  \"theme\": \"old\"\n}\n"] {
            let after = theme(before).unwrap();
            let now = set_one(&after, "b", 2.to_string()).unwrap();
            // As an editor would, at the end.
            let now = now.trim_end().trim_end_matches('}').trim_end().to_owned();
            let now = format!("{now},\n  \"c\": 3\n}}\n");
            let back = take_back(before, &after, &now).unwrap();
            assert!(!back.contains("hub") && !back.contains("follow"), "{back}");
            assert!(back.contains("\"b\"") && back.contains("\"c\": 3"));
            assert_eq!(back.contains("\"old\""), before.contains("old"));
            assert_eq!(back.contains("// one"), before.contains("// one"));
        }
        // Someone chose another theme since.
        let after = theme("{}").unwrap();
        let now = set_one(&after, "theme", "mine").unwrap();
        let back = take_back("{}", &after, &now).unwrap();
        assert!(back.contains("mine") && !back.contains("follow"), "{back}");
    }

    fn set_one(text: &str, key: &str, value: impl Into<Json>) -> Result<String> {
        set(text, &[(key, value.into())])
    }

    #[test]
    fn everything_stays_but_the_value_that_changes() {
        let text = "// mine\n{\n\t\"a\": 1, // one\n\t\"theme\": {\"mode\": \"dark\"}, /* old */\n\t\"url\": \"http://x/*not*/\", \n\t\"list\": [1, 2,],\n}\n";
        assert_eq!(
            set_one(text, "theme", "Nord dark").unwrap(),
            text.replace(r#"{"mode": "dark"}"#, r#""Nord dark""#)
        );
        assert!(
            set_one(text, "b", true)
                .unwrap()
                .starts_with("// mine\n{\n\t\"b\": true,\n\t\"a\": 1, // one")
        );
        assert_eq!(set_one("", "a", "x").unwrap(), "{\n  \"a\": \"x\"\n}\n");
        assert_eq!(
            set("{}", &[("a", true.into()), ("b", map! { "c": "d" })]).unwrap(),
            "{\n  \"b\": {\"c\":\"d\"},\n  \"a\": true\n}"
        );
        assert_eq!(
            set_one("{ // only a note\n}", "a", true).unwrap(),
            "{\n  \"a\": true\n // only a note\n}"
        );
        assert_eq!(
            set_one(r#"{"a":1,"a":2}"#, "a", false).unwrap(),
            r#"{"a":1,"a":false}"#,
            "the last one counts"
        );
        // Not only plain letters, before and after.
        let text = "\u{feff}{\"é\\\"\": \"ü\", /* ñ */ \"a\": -1.5e3, \"z\": null}";
        assert_eq!(
            set_one(text, "a", "ö").unwrap(),
            text.replace("-1.5e3", "\"ö\"")
        );
    }

    #[test]
    fn a_file_it_cannot_read_is_refused() {
        for broken in [
            "[]",
            "{",
            r#"{"a" 1}"#,
            r#"{"a":1 "b":2}"#,
            "{} x",
            r#"{"a": nope}"#,
            r#"{"a": }"#,
            r#"{"a": "b"#,
            "{\"a\": \"b\n\"}",
            r#"{"a\"#,
            "/*",
        ] {
            let error = set_one(broken, "a", true).unwrap_err();
            assert!(error.0.contains("left alone"), "{broken}");
        }
    }
}
