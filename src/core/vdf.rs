//! A minimal parser for Valve's KeyValues format.
//!
//! The format is used by `libraryfolders.vdf`, the `appmanifest_*.acf` files
//! and the `compatibilitytool.vdf` / `toolmanifest.vdf` of the compatibility
//! tools.

use std::collections::BTreeMap;

/// A value of a KeyValues document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VdfValue {
    /// A string.
    Text(String),
    /// A nested object.
    Object(BTreeMap<String, VdfValue>),
}

impl VdfValue {
    /// Returns the string of a text value.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            VdfValue::Text(text) => Some(text.as_str()),
            VdfValue::Object(_) => None,
        }
    }

    /// Returns the nested object.
    pub fn as_object(&self) -> Option<&BTreeMap<String, VdfValue>> {
        match self {
            VdfValue::Object(map) => Some(map),
            VdfValue::Text(_) => None,
        }
    }
}

/// A parsed KeyValues document.
pub type VdfObject = BTreeMap<String, VdfValue>;

/// The kind of a token.
#[derive(Clone, Debug, PartialEq, Eq)]
enum TokenKind {
    /// A quoted or bare string.
    Text,
    /// An opening brace.
    Open,
    /// A closing brace.
    Close,
}

/// A single token of the document.
#[derive(Clone, Debug)]
struct Token {
    kind: TokenKind,
    value: String,
}

/// Splits the document into tokens.
fn tokenize(input: &str) -> Vec<Token> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens: Vec<Token> = Vec::new();
    let mut index = 0usize;

    while index < chars.len() {
        let current = chars[index];

        if current == '"' {
            let mut value = String::new();
            index += 1;
            while index < chars.len() {
                let current = chars[index];
                if current == '\\' && index + 1 < chars.len() {
                    let next = chars[index + 1];
                    match next {
                        'n' => value.push('\n'),
                        't' => value.push('\t'),
                        other => value.push(other),
                    }
                    index += 2;
                    continue;
                }
                if current == '"' {
                    index += 1;
                    break;
                }
                value.push(current);
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Text,
                value,
            });
            continue;
        }

        if current == '{' {
            tokens.push(Token {
                kind: TokenKind::Open,
                value: "{".into(),
            });
            index += 1;
            continue;
        }

        if current == '}' {
            tokens.push(Token {
                kind: TokenKind::Close,
                value: "}".into(),
            });
            index += 1;
            continue;
        }

        if current == '/' && index + 1 < chars.len() && chars[index + 1] == '/' {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }

        if current.is_whitespace() {
            index += 1;
            continue;
        }

        // An unquoted token. Conditional expressions such as `[$WIN32]` are
        // ignored.
        let mut value = String::new();
        while index < chars.len()
            && !chars[index].is_whitespace()
            && chars[index] != '{'
            && chars[index] != '}'
            && chars[index] != '"'
        {
            value.push(chars[index]);
            index += 1;
        }
        if value.starts_with('[') {
            continue;
        }
        if !value.is_empty() {
            tokens.push(Token {
                kind: TokenKind::Text,
                value,
            });
        }
    }

    tokens
}

/// Parses a list of tokens into an object.
fn parse_object(tokens: &[Token], position: &mut usize) -> VdfObject {
    let mut result: VdfObject = BTreeMap::new();

    while *position < tokens.len() {
        let token = &tokens[*position];
        if token.kind == TokenKind::Close {
            *position += 1;
            break;
        }
        if token.kind != TokenKind::Text {
            *position += 1;
            continue;
        }

        let key = token.value.clone();
        *position += 1;

        let Some(next) = tokens.get(*position) else {
            break;
        };

        match next.kind {
            TokenKind::Open => {
                *position += 1;
                let nested = parse_object(tokens, position);
                result.insert(key, VdfValue::Object(nested));
            }
            TokenKind::Text => {
                let value = next.value.clone();
                *position += 1;
                result.insert(key, VdfValue::Text(value));
            }
            TokenKind::Close => {
                result.insert(key, VdfValue::Text(String::new()));
                *position += 1;
                break;
            }
        }
    }

    result
}

/// Parses a KeyValues document and returns the root object.
pub fn parse_vdf(input: &str) -> VdfObject {
    let tokens = tokenize(input);
    let mut position = 0usize;

    // The first token is the root key, e.g. "libraryfolders".
    let mut root_key = String::new();
    if let Some(first) = tokens.first() {
        if first.kind == TokenKind::Text {
            root_key = first.value.clone();
            position += 1;
        }
    }
    if tokens
        .get(position)
        .map(|token| token.kind == TokenKind::Open)
        == Some(true)
    {
        position += 1;
    }

    let contents = parse_object(&tokens, &mut position);
    if root_key.is_empty() {
        contents
    } else {
        let mut wrapper: VdfObject = BTreeMap::new();
        wrapper.insert(root_key, VdfValue::Object(contents));
        wrapper
    }
}

/// Reads a string value from a nested KeyValues object.
pub fn vdf_string(source: &VdfObject, path: &[&str]) -> String {
    let Some((key, rest)) = path.split_first() else {
        return String::new();
    };
    match source.get(*key) {
        Some(VdfValue::Text(text)) if rest.is_empty() => text.clone(),
        Some(VdfValue::Object(map)) => vdf_string(map, rest),
        _ => String::new(),
    }
}

/// Returns the child objects of an object.
pub fn vdf_children(source: &VdfObject) -> Vec<&VdfObject> {
    source
        .values()
        .filter_map(|value| value.as_object())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_library_manifest() {
        let text = r#"
"AppState"
{
	"appid"		"620"
	"name"		"Portal 2"
	"installdir"		"Portal 2"
}
"#;
        let parsed = parse_vdf(text);
        assert_eq!(vdf_string(&parsed, &["AppState", "appid"]), "620");
        assert_eq!(vdf_string(&parsed, &["AppState", "name"]), "Portal 2");
    }

    #[test]
    fn parses_the_new_library_layout() {
        let text = r#"
"libraryfolders"
{
	"paths"
	{
		"0"
		{
			"path"		"/mnt/games/SteamLibrary"
		}
	}
}
"#;
        let parsed = parse_vdf(text);
        let paths = parsed.get("libraryfolders").unwrap().as_object().unwrap();
        let inner = paths.get("paths").unwrap().as_object().unwrap();
        let first = inner.get("0").unwrap().as_object().unwrap();
        assert_eq!(vdf_string(first, &["path"]), "/mnt/games/SteamLibrary");
    }

    #[test]
    fn ignores_comments_and_conditions() {
        let text = "\"root\"\n{\n// a comment\n[$WIN32]\n\"key\" \"value\"\n}";
        let parsed = parse_vdf(text);
        assert_eq!(vdf_string(&parsed, &["root", "key"]), "value");
    }
}
