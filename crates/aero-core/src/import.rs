//! Importação local de favoritos nos formatos HTML (Netscape/Chromium) e JSON do Chromium.
//! Nada é enviado para a rede; a leitura é feita do arquivo escolhido pelo usuário.

use crate::data::AeroStore;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedBookmark {
    pub title: String,
    pub url: String,
    pub folder: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub added: usize,
    pub duplicates: usize,
    pub invalid: usize,
}

fn is_http_url(url: &str) -> bool {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    (lower.starts_with("http://") && u.len() > 7) || (lower.starts_with("https://") && u.len() > 8)
}

pub fn decode_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        if let Some(semi) = after.find(';') {
            if semi <= 10 {
                let ent = &after[..semi];
                let decoded: Option<char> = match ent {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some(' '),
                    _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                        u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32)
                    }
                    _ if ent.starts_with('#') => {
                        ent[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(c) = decoded {
                    out.push(c);
                    rest = &after[semi + 1..];
                    continue;
                }
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

fn strip_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut depth = 0usize;
    for ch in input.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Extrai o valor de um atributo HTML (aspas duplas, simples ou sem aspas).
fn extract_attr(tag: &str, attr: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = attr.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut from = 0usize;
    while let Some(rel) = lower[from..].find(&needle) {
        let pos = from + rel;
        from = pos + needle.len();
        if pos > 0 {
            let prev = bytes[pos - 1];
            if !prev.is_ascii_whitespace() {
                continue;
            }
        }
        let mut j = pos + needle.len();
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= bytes.len() || bytes[j] != b'=' {
            continue;
        }
        j += 1;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        if j >= bytes.len() {
            return None;
        }
        let quote = bytes[j];
        if quote == b'"' || quote == b'\'' {
            j += 1;
            let start = j;
            while j < bytes.len() && bytes[j] != quote {
                j += 1;
            }
            return Some(tag[start..j].to_string());
        }
        let start = j;
        while j < bytes.len() && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>' {
            j += 1;
        }
        return Some(tag[start..j].to_string());
    }
    None
}

/// Lê o formato HTML de favoritos exportado por navegadores (Netscape Bookmark File).
pub fn parse_bookmarks_html(html: &str) -> Vec<ImportedBookmark> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut stack: Vec<String> = Vec::new();
    let mut pending_h3: Option<String> = None;
    let mut i = 0usize;

    while let Some(rel) = lower[i..].find('<') {
        let start = i + rel;
        let Some(gtre) = lower[start..].find('>') else {
            break;
        };
        let end = start + gtre;
        let tag_raw = &html[start + 1..end];
        let tag_trim = tag_raw.trim();
        let closing = tag_trim.starts_with('/');
        let body = if closing { &tag_trim[1..] } else { tag_trim };
        let name_end = body
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(body.len());
        let name = body[..name_end].to_ascii_lowercase();
        i = end + 1;

        match name.as_str() {
            "dl" => {
                if closing {
                    if stack.len() > 1 {
                        stack.pop();
                    } else {
                        stack.clear();
                    }
                } else if let Some(folder) = pending_h3.take() {
                    let f = if folder.trim().is_empty() {
                        "Importados".to_string()
                    } else {
                        folder.trim().to_string()
                    };
                    stack.push(f);
                } else if stack.is_empty() {
                    stack.push("Importados".to_string());
                }
            }
            "h3" if !closing => {
                if let Some(cend) = lower[i..].find("</h3>") {
                    let inner = &html[i..i + cend];
                    let title = decode_html(strip_tags(inner).trim());
                    if !title.is_empty() {
                        pending_h3 = Some(title);
                    }
                    i += cend + 5;
                }
            }
            "a" if !closing => {
                let href = extract_attr(tag_raw, "href").map(|h| decode_html(h.trim()));
                if let Some(cend) = lower[i..].find("</a>") {
                    let inner = &html[i..i + cend];
                    let title = decode_html(strip_tags(inner).trim());
                    i += cend + 4;
                    if let Some(url) = href {
                        if is_http_url(&url) {
                            let folder = stack
                                .last()
                                .cloned()
                                .unwrap_or_else(|| "Importados".to_string());
                            out.push(ImportedBookmark {
                                title: if title.is_empty() { url.clone() } else { title },
                                url,
                                folder,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    out
}

fn walk_chromium_node(node: &Value, parent_folder: &str, out: &mut Vec<ImportedBookmark>) {
    let node_type = node.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if node_type == "url" {
        let url = node.get("url").and_then(|v| v.as_str()).unwrap_or("").trim();
        if is_http_url(url) {
            let title = node
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| url.to_string());
            out.push(ImportedBookmark {
                title,
                url: url.to_string(),
                folder: parent_folder.to_string(),
            });
        }
        return;
    }
    let folder_name = node.get("name").and_then(|v| v.as_str()).map(|s| s.trim());
    let folder = match (node_type, folder_name) {
        ("folder", Some(n)) if !n.is_empty() => n,
        _ => parent_folder,
    };
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for child in children {
            walk_chromium_node(child, folder, out);
        }
    }
}

/// Lê o arquivo JSON `Bookmarks` do Chromium/Chrome/Edge (ou um objeto/array com `children`).
pub fn parse_chromium_bookmarks(json: &str) -> Vec<ImportedBookmark> {
    let Ok(root) = serde_json::from_str::<Value>(json) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(roots) = root.get("roots").and_then(|v| v.as_object()) {
        for (key, node) in roots {
            let base = if key == "bookmark_bar" {
                "Importados"
            } else {
                "Importados"
            };
            walk_chromium_node(node, base, &mut out);
        }
    } else if root.is_array() {
        for node in root.as_array().into_iter().flatten() {
            walk_chromium_node(node, "Importados", &mut out);
        }
    } else {
        walk_chromium_node(&root, "Importados", &mut out);
    }
    out
}

/// Detecta o formato pelo nome do arquivo ou pelo conteúdo.
pub fn parse_bookmarks_file(filename: &str, content: &str) -> Vec<ImportedBookmark> {
    let lower_name = filename.to_ascii_lowercase();
    let trimmed = content.trim_start_matches('\u{feff}').trim_start();
    let looks_json = lower_name.ends_with(".json")
        || trimmed.starts_with('{')
        || trimmed.starts_with('[');
    if looks_json {
        let parsed = parse_chromium_bookmarks(trimmed);
        if !parsed.is_empty() || lower_name.ends_with(".json") {
            return parsed;
        }
    }
    parse_bookmarks_html(content)
}

impl AeroStore {
    /// Importa favoritos ignorando duplicados e endereços inválidos.
    pub fn import_bookmarks(&mut self, items: &[ImportedBookmark]) -> ImportSummary {
        let mut summary = ImportSummary::default();
        for item in items {
            let url = item.url.trim();
            if !is_http_url(url) {
                summary.invalid += 1;
                continue;
            }
            if self
                .bookmarks
                .iter()
                .any(|b| b.url.trim().eq_ignore_ascii_case(url))
            {
                summary.duplicates += 1;
                continue;
            }
            let title = if item.title.trim().is_empty() {
                url.to_string()
            } else {
                item.title.trim().to_string()
            };
            let folder = if item.folder.trim().is_empty() {
                "Importados".to_string()
            } else {
                item.folder.trim().to_string()
            };
            self.add_bookmark(&title, url, &folder);
            summary.added += 1;
        }
        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_netscape_com_pastas_e_entidades() {
        let html = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<TITLE>Bookmarks</TITLE>
<H1>Bookmarks</H1>
<DL><p>
  <DT><A HREF="https://rust-lang.org/" ADD_DATE="1">Rust &amp; Cargo</A>
  <DT><H3>Estudos</H3>
  <DL><p>
    <DT><A HREF='https://example.com/a?b=1&amp;c=2'>Exemplo &#231; &#xE3;o</A>
    <DT><A HREF="javascript:alert(1)">Ruim</A>
    <DT><A HREF="https://docs.rs/">Docs</A>
  </DL><p>
</DL><p>"#;
        let items = parse_bookmarks_html(html);
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].url, "https://rust-lang.org/");
        assert_eq!(items[0].title, "Rust & Cargo");
        assert_eq!(items[0].folder, "Importados");
        assert_eq!(items[1].url, "https://example.com/a?b=1&c=2");
        assert_eq!(items[1].title, "Exemplo ç ão");
        assert_eq!(items[1].folder, "Estudos");
        assert_eq!(items[2].title, "Docs");
    }

    #[test]
    fn json_chromium_com_subpastas() {
        let json = r#"{
          "roots": {
            "bookmark_bar": {
              "type": "folder", "name": "Barra",
              "children": [
                {"type": "url", "name": "Rust", "url": "https://rust-lang.org/"},
                {"type": "folder", "name": "Trabalho", "children": [
                  {"type": "url", "name": "Docs", "url": "https://docs.rs/"},
                  {"type": "url", "name": "Local", "url": "file:///C:/x"}
                ]}
              ]
            }
          }
        }"#;
        let items = parse_bookmarks_file("Bookmarks.json", json);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].folder, "Barra");
        assert_eq!(items[1].folder, "Trabalho");
        assert!(items.iter().all(|i| i.url.starts_with("https://")));
    }

    #[test]
    fn importacao_ignora_duplicados_e_invalidos() {
        let mut store = AeroStore::default();
        let items = vec![
            ImportedBookmark {
                title: "Rust".into(),
                url: "https://rust-lang.org/".into(),
                folder: "Estudos".into(),
            },
            ImportedBookmark {
                title: "Rust repetido".into(),
                url: "https://RUST-LANG.org/".into(),
                folder: "Outra".into(),
            },
            ImportedBookmark {
                title: "Inválido".into(),
                url: "javascript:alert(1)".into(),
                folder: "".into(),
            },
        ];
        let s = store.import_bookmarks(&items);
        assert_eq!(s.added, 1);
        assert_eq!(s.duplicates, 1);
        assert_eq!(s.invalid, 1);
        assert_eq!(store.bookmarks.len(), 1);
        assert_eq!(store.bookmarks[0].folder, "Estudos");
        // Reimportar o mesmo arquivo não duplica.
        let s2 = store.import_bookmarks(&items);
        assert_eq!(s2.added, 0);
        assert_eq!(store.bookmarks.len(), 1);
    }

    #[test]
    fn deteccao_por_conteudo_e_bom_utf8() {
        let html = "\u{feff}<DL><p><DT><A HREF=\"https://example.com/\">Exemplo</A></DL>";
        let items = parse_bookmarks_file("favoritos.html", html);
        assert_eq!(items.len(), 1);
        assert_eq!(decode_html("a &lt; b &amp;&amp; c &gt; d"), "a < b && c > d");
    }
}
