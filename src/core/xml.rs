//! `config.xml` writer and reader.
//!
//! The output is byte-compatible with the `XmlSerializer` of the Windows
//! SmartSteamEmu launcher (`CConfig` / `CApp`):
//!
//! * root element `Config` with the `xsd`/`xsi` namespace declarations
//! * 2 space indentation, `\r\n` line endings, `<Empty />` for empty nodes
//! * `List<string>` members are wrapped and use `<string>` items
//! * `[XmlElement("AppList")] List<CApp>` is a *repeating* element, i.e. one
//!   `<AppList>` element per game (no wrapper, no `<CApp>` item name)
//! * `KVDlc` items are `<Dlc>` elements because of its `XmlType("Dlc")`
//! * booleans are written as `true` / `false`, enums by name

use crate::core::defaults::{
    as_dlcs, as_flag, as_list, as_number, as_text, default_game_entry, default_global_config,
    game_list, normalise_game_entry, normalise_global_config, ConfigValue, DlcEntry, FieldKind,
    GameEntry, GlobalConfig, GAME_FIELDS, GLOBAL_FIELDS,
};

const NEWLINE: &str = "\r\n";

/// Escapes the characters that are not allowed in XML text.
pub fn escape_xml_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Writes invalid XML 1.0 characters as numeric references (like .NET).
fn sanitize_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for char in value.chars() {
        let code = char as u32;
        let ok = matches!(code, 0x09 | 0x0A | 0x0D)
            || (0x20..=0xD7FF).contains(&code)
            || (0xE000..=0xFFFD).contains(&code)
            || (0x10000..=0x10FFFF).contains(&code);
        if ok {
            out.push(char);
        } else {
            out.push_str(&format!("&#x{code:X};"));
        }
    }
    out
}

/// A very small XML writer that reproduces the layout of .NET's serializer.
struct XmlWriter {
    lines: Vec<String>,
    depth: usize,
}

impl XmlWriter {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            depth: 0,
        }
    }

    fn indent(&self) -> String {
        "  ".repeat(self.depth)
    }

    fn raw(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }

    fn open(&mut self, name: &str) {
        let line = format!("{}<{}>", self.indent(), name);
        self.lines.push(line);
        self.depth += 1;
    }

    fn close(&mut self, name: &str) {
        self.depth -= 1;
        let line = format!("{}</{}>", self.indent(), name);
        self.lines.push(line);
    }

    /// Writes `<name />` – used for empty collections and empty strings.
    fn empty(&mut self, name: &str) {
        let line = format!("{}<{} />", self.indent(), name);
        self.lines.push(line);
    }

    /// Writes `<name>value</name>` on a single line.
    fn leaf(&mut self, name: &str, value: &str) {
        let line = format!(
            "{}<{}>{}</{}>",
            self.indent(),
            name,
            escape_xml_text(&sanitize_text(value)),
            name
        );
        self.lines.push(line);
    }

    /// Writes a list of strings wrapped in `<name><string>..</string></name>`.
    fn string_list(&mut self, name: &str, values: &[String]) {
        if values.is_empty() {
            self.empty(name);
            return;
        }
        self.open(name);
        for value in values {
            self.leaf("string", value);
        }
        self.close(name);
    }

    fn finish(self) -> String {
        self.lines.join(NEWLINE)
    }
}

/// The text representation of a configuration value.
fn value_text(value: Option<&ConfigValue>, kind: FieldKind) -> String {
    match kind {
        FieldKind::Bool => {
            if as_flag(value) {
                "true".to_string()
            } else {
                "false".to_string()
            }
        }
        FieldKind::Int | FieldKind::Tri => as_number(value).to_string(),
        FieldKind::List => as_list(value).join(", "),
        _ => as_text(value),
    }
}

/// Writes a single `<AppList>` element.
///
/// The member order mirrors the declaration order of the `CApp` class.
fn write_app(writer: &mut XmlWriter, app: &GameEntry) {
    writer.open("AppList");
    writer.string_list("BroadcastAddress", &as_list(app.get("BroadcastAddress")));

    let dlcs = as_dlcs(app.get("DlcList"));
    if dlcs.is_empty() {
        writer.empty("DlcList");
    } else {
        writer.open("DlcList");
        for dlc in &dlcs {
            writer.open("Dlc");
            writer.leaf("DlcId", &dlc.dlc_id);
            writer.leaf("DlcName", &dlc.dlc_name);
            writer.leaf("Disabled", if dlc.disabled { "true" } else { "false" });
            writer.close("Dlc");
        }
        writer.close("DlcList");
    }

    writer.string_list("DirectPatchList", &as_list(app.get("DirectPatchList")));

    for desc in GAME_FIELDS {
        if matches!(desc.key, "BroadcastAddress" | "DlcList" | "DirectPatchList") {
            continue;
        }
        writer.leaf(desc.key, &value_text(app.get(desc.key), desc.kind));
    }

    writer.close("AppList");
}

/// Serialises the configuration into the SmartSteamEmu `config.xml` format.
pub fn serialise_config(config: &GlobalConfig) -> String {
    let mut writer = XmlWriter::new();
    writer.raw("<?xml version=\"1.0\" encoding=\"utf-8\"?>");
    writer.raw(
        "<Config xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\" \
xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">",
    );
    writer.depth = 1;

    for app in game_list(config) {
        write_app(&mut writer, &app);
    }

    for desc in GLOBAL_FIELDS {
        if desc.kind == FieldKind::List {
            writer.string_list(desc.key, &as_list(config.get(desc.key)));
        } else {
            writer.leaf(desc.key, &value_text(config.get(desc.key), desc.kind));
        }
    }

    writer.depth = 0;
    writer.raw("</Config>");
    writer.finish()
}

/// A node of the parsed XML document.
#[derive(Clone, Debug, Default)]
pub struct XmlNode {
    /// The tag name.
    pub name: String,
    /// The text content of the element.
    pub text: String,
    /// The child elements.
    pub children: Vec<XmlNode>,
}

impl XmlNode {
    /// Returns the first child with the given name.
    pub fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find(|node| node.name == name)
    }

    /// Returns the text of the first child with the given name.
    pub fn child_text(&self, name: &str) -> Option<String> {
        self.child(name).map(|node| node.text.clone())
    }

    /// Returns all children with the given name.
    pub fn children_named(&self, name: &str) -> Vec<&XmlNode> {
        self.children
            .iter()
            .filter(|node| node.name == name)
            .collect()
    }
}

/// Decodes the XML entities of a text.
fn decode_entities(value: &str) -> String {
    if !value.contains('&') {
        return value.to_string();
    }
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(index) = rest.find('&') {
        out.push_str(&rest[..index]);
        rest = &rest[index..];
        if let Some(end) = rest.find(';') {
            let entity = &rest[1..end];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => {
                    if let Some(hex) = entity
                        .strip_prefix("#x")
                        .or_else(|| entity.strip_prefix("#X"))
                    {
                        u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                    } else {
                        entity
                            .strip_prefix('#')
                            .and_then(|decimal| decimal.parse::<u32>().ok())
                            .and_then(char::from_u32)
                    }
                }
            };
            match decoded {
                Some(char) => {
                    out.push(char);
                    rest = &rest[end + 1..];
                }
                None => {
                    out.push('&');
                    rest = &rest[1..];
                }
            }
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Parses an XML document into a tree of nodes.
///
/// The parser is deliberately tolerant: it understands elements, attributes,
/// comments, self closing tags and the five predefined entities.  Everything
/// else is treated as text.
pub fn parse_xml(text: &str) -> Option<XmlNode> {
    let bytes: Vec<char> = text.chars().collect();
    let mut index = 0usize;
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;

    while index < bytes.len() {
        if bytes[index] == '<' {
            // Look ahead for comments, declarations and closing tags.
            if text_starts_with(&bytes, index, "<!--") {
                match find(&bytes, index, "-->") {
                    Some(end) => {
                        index = end + 3;
                        continue;
                    }
                    None => break,
                }
            }
            if text_starts_with(&bytes, index, "<?") {
                match find(&bytes, index, "?>") {
                    Some(end) => {
                        index = end + 2;
                        continue;
                    }
                    None => break,
                }
            }
            if text_starts_with(&bytes, index, "</") {
                let end = match find(&bytes, index, ">") {
                    Some(end) => end,
                    None => break,
                };
                let name: String = bytes[index + 2..end].iter().collect();
                let name = name.trim().to_string();
                if let Some(mut node) = stack.pop() {
                    node.name = node.name.trim().to_string();
                    let _ = name;
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(node),
                        None => root = Some(node),
                    }
                }
                index = end + 1;
                continue;
            }

            // An opening tag.
            let end = match find_tag_end(&bytes, index) {
                Some(end) => end,
                None => break,
            };
            let raw: String = bytes[index + 1..end].iter().collect();
            let raw = raw.trim();
            let self_closing = raw.ends_with('/');
            let raw = raw.trim_end_matches('/').trim();
            let name = raw
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let node = XmlNode {
                name,
                text: String::new(),
                children: Vec::new(),
            };
            index = end + 1;
            if self_closing {
                match stack.last_mut() {
                    Some(parent) => parent.children.push(node),
                    None => root = Some(node),
                }
            } else {
                stack.push(node);
            }
            continue;
        }

        // Text content.
        let start = index;
        while index < bytes.len() && bytes[index] != '<' {
            index += 1;
        }
        let raw: String = bytes[start..index].iter().collect();
        if let Some(node) = stack.last_mut() {
            node.text.push_str(&decode_entities(&raw));
        }
    }

    // An unclosed document still yields what was parsed so far.
    while let Some(node) = stack.pop() {
        match stack.last_mut() {
            Some(parent) => parent.children.push(node),
            None => root = Some(node),
        }
    }

    root
}

fn text_starts_with(chars: &[char], index: usize, needle: &str) -> bool {
    let needle: Vec<char> = needle.chars().collect();
    if index + needle.len() > chars.len() {
        return false;
    }
    chars[index..index + needle.len()] == needle[..]
}

fn find(chars: &[char], from: usize, needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || chars.len() < needle.len() {
        return None;
    }
    (from..=chars.len() - needle.len())
        .find(|&start| chars[start..start + needle.len()] == needle[..])
}

/// Finds the `>` that closes a tag, ignoring the ones inside attribute values.
fn find_tag_end(chars: &[char], from: usize) -> Option<usize> {
    let mut index = from + 1;
    let mut quote: Option<char> = None;
    while index < chars.len() {
        let current = chars[index];
        match quote {
            Some(active) => {
                if current == active {
                    quote = None;
                }
            }
            None => {
                if current == '"' || current == '\'' {
                    quote = Some(current);
                } else if current == '>' {
                    return Some(index);
                }
            }
        }
        index += 1;
    }
    None
}

/// Reads a `<name><string>…</string></name>` list.
fn string_list(node: Option<&XmlNode>) -> Vec<String> {
    let Some(node) = node else {
        return Vec::new();
    };
    node.children_named("string")
        .into_iter()
        .map(|child| child.text.trim().to_string())
        .filter(|text| !text.is_empty())
        .collect()
}

/// Reads a `<DlcList><Dlc>…</Dlc></DlcList>` list.
fn dlc_list(node: Option<&XmlNode>) -> Vec<DlcEntry> {
    let Some(node) = node else {
        return Vec::new();
    };
    node.children_named("Dlc")
        .into_iter()
        .map(|dlc| DlcEntry {
            dlc_id: dlc
                .child_text("DlcId")
                .unwrap_or_default()
                .trim()
                .to_string(),
            dlc_name: dlc
                .child_text("DlcName")
                .unwrap_or_default()
                .trim()
                .to_string(),
            disabled: matches!(
                dlc.child_text("Disabled").unwrap_or_default().trim(),
                "true" | "1" | "True"
            ),
        })
        .collect()
}

/// Parses a `config.xml`.
///
/// Unknown elements are ignored and missing elements fall back to the
/// defaults, so configuration files written by older or newer SmartSteamEmu
/// releases can still be imported.
pub fn parse_config(text: &str) -> GlobalConfig {
    let defaults = default_global_config();
    let Some(root) = parse_xml(text) else {
        return defaults;
    };
    if root.name != "Config" {
        return defaults;
    }

    let mut config = defaults.clone();
    config.insert("m_Apps".into(), ConfigValue::Games(Vec::new()));

    for app_node in root.children_named("AppList") {
        let mut app = default_game_entry();
        app.insert(
            "BroadcastAddress".into(),
            ConfigValue::List(string_list(app_node.child("BroadcastAddress"))),
        );
        app.insert(
            "DlcList".into(),
            ConfigValue::Dlcs(dlc_list(app_node.child("DlcList"))),
        );
        app.insert(
            "DirectPatchList".into(),
            ConfigValue::List(string_list(app_node.child("DirectPatchList"))),
        );
        for desc in GAME_FIELDS {
            if matches!(desc.key, "BroadcastAddress" | "DlcList" | "DirectPatchList") {
                continue;
            }
            let Some(text) = app_node.child_text(desc.key) else {
                continue;
            };
            let text = text.trim();
            let value = match desc.kind {
                FieldKind::Bool => ConfigValue::Flag(matches!(text, "true" | "1" | "True")),
                FieldKind::Int | FieldKind::Tri => ConfigValue::Number(text.parse().unwrap_or(0)),
                _ => ConfigValue::Text(text.to_string()),
            };
            app.insert(desc.key.to_string(), value);
        }
        let normalised = normalise_game_entry(app);
        let games = match config.get("m_Apps") {
            Some(ConfigValue::Games(games)) => games.clone(),
            _ => Vec::new(),
        };
        let mut games = games;
        games.push(normalised);
        config.insert("m_Apps".into(), ConfigValue::Games(games));
    }

    for desc in GLOBAL_FIELDS {
        if desc.kind == FieldKind::List {
            if root.child(desc.key).is_some() {
                let mut values = string_list(root.child(desc.key));
                // The upstream launcher removes the duplicates of the master
                // servers and of the broadcast addresses after the load.
                if matches!(desc.key, "MasterServerAddress" | "BroadcastAddress") {
                    let mut unique: Vec<String> = Vec::new();
                    for value in values {
                        if !unique.contains(&value) {
                            unique.push(value);
                        }
                    }
                    values = unique;
                }
                config.insert(desc.key.to_string(), ConfigValue::List(values));
            }
        } else {
            let Some(text) = root.child_text(desc.key) else {
                continue;
            };
            let text = text.trim();
            let value = match desc.kind {
                FieldKind::Bool => ConfigValue::Flag(matches!(text, "true" | "1" | "True")),
                FieldKind::Int | FieldKind::Tri => ConfigValue::Number(text.parse().unwrap_or(0)),
                _ => ConfigValue::Text(text.to_string()),
            };
            config.insert(desc.key.to_string(), value);
        }
    }

    normalise_global_config(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_upstream_layout() {
        let mut config = default_global_config();
        let mut app = default_game_entry();
        app.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        app.insert("AppId".into(), ConfigValue::Number(620));
        app.insert(
            "BroadcastAddress".into(),
            ConfigValue::List(vec!["1.2.3.4".into()]),
        );
        config.insert("m_Apps".into(), ConfigValue::Games(vec![app]));

        let xml = serialise_config(&config);
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
        assert!(xml.contains("<Config xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\""));
        assert!(xml.contains("  <AppList>"));
        assert!(xml.contains("    <GameName>Portal 2</GameName>"));
        assert!(xml.contains("    <BroadcastAddress>"));
        assert!(xml.contains("      <string>1.2.3.4</string>"));
        assert!(xml.contains("    <AppId>620</AppId>"));
        assert!(xml.contains("  <MasterServerAddress>"));
        assert!(xml.contains("</Config>"));
        assert!(xml.contains("\r\n"));
    }

    #[test]
    fn round_trips_a_configuration() {
        let mut config = default_global_config();
        let mut app = default_game_entry();
        app.insert("GameName".into(), ConfigValue::Text("Portal 2".into()));
        app.insert("AppId".into(), ConfigValue::Number(620));
        app.insert(
            "DlcList".into(),
            ConfigValue::Dlcs(vec![DlcEntry {
                dlc_id: "1".into(),
                dlc_name: "Test".into(),
                disabled: false,
            }]),
        );
        config.insert("m_Apps".into(), ConfigValue::Games(vec![app]));

        let parsed = parse_config(&serialise_config(&config));
        let games = game_list(&parsed);
        assert_eq!(games.len(), 1);
        assert_eq!(as_text(games[0].get("GameName")), "Portal 2");
        assert_eq!(as_number(games[0].get("AppId")), 620);
        assert_eq!(as_dlcs(games[0].get("DlcList")).len(), 1);
    }

    #[test]
    fn round_trips_the_list_settings() {
        let mut config = default_global_config();
        config.insert(
            "MasterServerAddress".into(),
            ConfigValue::List(vec!["1.2.3.4:27010".into()]),
        );
        config.insert(
            "BroadcastAddress".into(),
            ConfigValue::List(vec!["255.255.255.255".into()]),
        );

        let xml = serialise_config(&config);
        assert!(xml.contains("  <MasterServerAddress>"));
        assert!(xml.contains("    <string>1.2.3.4:27010</string>"));

        let parsed = parse_config(&xml);
        assert_eq!(
            as_list(parsed.get("MasterServerAddress")),
            vec!["1.2.3.4:27010"]
        );
        assert_eq!(
            as_list(parsed.get("BroadcastAddress")),
            vec!["255.255.255.255"]
        );
    }

    #[test]
    fn falls_back_to_the_defaults_for_broken_files() {
        let config = parse_config("this is not xml");
        assert!(config.contains_key("MasterServerAddress"));
        assert!(game_list(&config).is_empty());
    }

    #[test]
    fn escapes_special_characters() {
        let mut config = default_global_config();
        config.insert("PersonaName".into(), ConfigValue::Text("a & b < c".into()));
        let xml = serialise_config(&config);
        assert!(xml.contains("a &amp; b &lt; c"));
        let parsed = parse_config(&xml);
        assert_eq!(as_text(parsed.get("PersonaName")), "a & b < c");
    }
}
