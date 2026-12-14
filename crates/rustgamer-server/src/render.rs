//! Minik şablon motoru ve Markdown dönüştürücü.
//!
//! Sunucu tarafında şablon motoru kullanmamak, harici bağımlılıkları az
//! tutmak ve render sırasında kullanıcı verisini güvenle kaçırmak için
//! `{{anahtar}}` biçiminde basit bir yerine koyma yeterli görüldü.

/// HTML kaçışı.
pub fn esc(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Şablonu verilen değişkenlerle doldurur.
///
/// Tek geçişte çalışır; bir değişkenin değeri başka bir yer tutucu içerirse
/// o yer tutucu yanlışlıkla değiştirilmez.
pub fn render(template: &str, vars: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let key = after[..end].trim();
        match vars.iter().find(|(k, _)| *k == key) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[start..start + 2 + end + 2]),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Markdown kaynağını basit HTML'e çevirir.
///
/// Desteklenenler: başlıklar, listeler, kod blokları, alıntılar, yatay çizgi,
/// tablolar, paragraflar ve satır içi `kod`, **kalın**, *italik*, [bağlantı](url).
///
/// Satırlar kaydırılmış metinlerde listelerin sürekli numaralanmasını ve
/// madde işaretlerinin her satırda yeniden başlamasını engeller: madde
/// devam satırları bir önceki öğeye eklenir.
pub fn markdown_to_html(source: &str) -> String {
    let mut out = String::new();
    let mut code_open = false;
    let mut code_wrapped = false;
    let mut paragraph: Vec<String> = Vec::new();
    let mut list: Option<List> = None;

    let lines: Vec<&str> = source.lines().collect();
    let mut index = 0usize;

    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            if code_open {
                out.push_str("</code></pre>");
                if code_wrapped {
                    out.push_str("</div>");
                }
                out.push('\n');
                code_open = false;
                code_wrapped = false;
            } else {
                let language = trimmed.trim_start_matches('`').trim();
                if language.is_empty() {
                    out.push_str("<pre><code>");
                } else {
                    out.push_str("<div class=\"codeblock\"><div class=\"codeblock-head\">");
                    out.push_str("<span class=\"codeblock-lang\">");
                    out.push_str(&esc(language));
                    out.push_str("</span></div><pre><code class=\"language-");
                    out.push_str(&esc(language));
                    out.push_str("\">");
                    code_wrapped = true;
                }
                code_open = true;
            }
            index += 1;
            continue;
        }

        if code_open {
            out.push_str(&esc(line));
            out.push('\n');
            index += 1;
            continue;
        }

        // Tablo: `| hücre | hücre |` + ayırıcı satırı (`|---|---|`).
        if trimmed.starts_with('|')
            && index + 1 < lines.len()
            && is_table_separator(lines[index + 1].trim())
        {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);

            let header = parse_table_row(trimmed);
            index += 2;
            let mut rows: Vec<Vec<String>> = Vec::new();
            while index < lines.len() {
                let row = lines[index].trim();
                if !row.starts_with('|') {
                    break;
                }
                rows.push(parse_table_row(row));
                index += 1;
            }

            out.push_str("<div class=\"table-wrap\"><table><thead><tr>");
            for cell in &header {
                out.push_str("<th>");
                out.push_str(&inline(cell));
                out.push_str("</th>");
            }
            out.push_str("</tr></thead><tbody>");
            for row in &rows {
                out.push_str("<tr>");
                for cell in row {
                    out.push_str("<td>");
                    out.push_str(&inline(cell));
                    out.push_str("</td>");
                }
                out.push_str("</tr>");
            }
            out.push_str("</tbody></table></div>\n");
            continue;
        }

        if trimmed.is_empty() {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            index += 1;
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("#### ") {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            out.push_str("<h4>");
            out.push_str(&inline(rest));
            out.push_str("</h4>\n");
            $index += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            out.push_str("<h3>");
            out.push_str(&inline(rest));
            out.push_str("</h3>\n");
            $index += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            out.push_str("<h2>");
            out.push_str(&inline(rest));
            out.push_str("</h2>\n");
            $index += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            out.push_str("<h1>");
            out.push_str(&inline(rest));
            out.push_str("</h1>\n");
            $index += 1;
            continue;
        }

        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            out.push_str("<hr>\n");
            $index += 1;
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("> ") {
            flush_paragraph(&mut paragraph, &mut out);
            flush_list(&mut list, &mut out);
            out.push_str("<blockquote>");
            out.push_str(&inline(rest));
            out.push_str("</blockquote>\n");
            $index += 1;
            continue;
        }

        let bullet = trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ");
        let ordered = trimmed
            .split_once(". ")
            .map(|(head, _)| !head.is_empty() && head.chars().all(|c| c.is_ascii_digit()))
            .unwrap_or(false);

        if bullet || ordered {
            flush_paragraph(&mut paragraph, &mut out);
            let tag = if bullet { ListTag::Unordered } else { ListTag::Ordered };
            if list.as_ref().map(|l| l.tag) != Some(tag) {
                flush_list(&mut list, &mut out);
                list = Some(List {
                    tag,
                    items: Vec::new(),
                });
            }
            let text = if bullet {
                trimmed[2..].trim()
            } else {
                trimmed.split_once(". ").map(|(_, r)| r).unwrap_or("")
            };
            if let Some(list) = list.as_mut() {
                list.items.push(inline(text));
            }
            $index += 1;
            continue;
        }

        // Madde işareti olmayan satır: açık bir listenin son maddesinin devamı
        // değilse paragraf metnidir.
        if let Some(list) = list.as_mut() {
            if let Some(item) = list.items.last_mut() {
                item.push(' ');
                item.push_str(&inline(trimmed));
                $index += 1;
                continue;
            }
        }
        paragraph.push(trimmed.to_string());
    }

    if code_open {
        out.push_str("</code></pre>");
        if code_wrapped {
            out.push_str("</div>");
        }
        out.push('\n');
    }
    flush_paragraph(&mut paragraph, &mut out);
    flush_list(&mut list, &mut out);
    out
}

/// Listenin türü (`ul` mi `ol` mi).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListTag {
    Unordered,
    Ordered,
}

impl ListTag {
    /// HTML etiketi.
    fn tag(self) -> &'static str {
        match self {
            ListTag::Unordered => "ul",
            ListTag::Ordered => "ol",
        }
    }
}

/// Açık liste ve maddeleri.
struct List {
    tag: ListTag,
    items: Vec<String>,
}

fn flush_paragraph(paragraph: &mut Vec<String>, out: &mut String) {
    if paragraph.is_empty() {
        return;
    }
    let text = paragraph.join(" ");
    out.push_str("<p>");
    out.push_str(&inline(&text));
    out.push_str("</p>\n");
    paragraph.clear();
}

fn flush_list(list: &mut Option<List>, out: &mut String) {
    let Some(list) = list.take() else {
        return;
    };
    out.push('<');
    out.push_str(list.tag.tag());
    out.push_str(">\n");
    for item in &list.items {
        out.push_str("<li>");
        out.push_str(item);
        out.push_str("</li>\n");
    }
    out.push_str("</");
    out.push_str(list.tag.tag());
    out.push_str(">\n");
}

/// Belgenin başındaki `# Başlık` satırını kaldırır.
///
/// Bölüm sayfası başlığı zaten gösterdiği için talimatlardaki tekrarlı
/// üst düzey başlık metinde görünmez.
pub fn strip_leading_heading(source: &str) -> &str {
    let trimmed = source.trim_start_matches('\u{feff}');
    let Some(after) = trimmed.strip_prefix("# ") else {
        return trimmed;
    };
    // Başlık satırının kalanını ve ardından gelen boş satırları at.
    let tail = match after.split_once('\n') {
        Some((_, tail)) => tail,
        None => "",
    };
    tail.trim_start_matches('\n')
}

/// Satır içi biçimlendirmeyi uygular.
fn inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];

        if c == '`' {
            if let Some(end) = find_char(&chars, i + 1, '`') {
                let inner: String = chars[i + 1..end].iter().collect();
                out.push_str("<code>");
                out.push_str(&esc(&inner));
                out.push_str("</code>");
                i = end + 1;
                $index += 1;
                continue;
            }
        }

        if c == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            if let Some(end) = find_seq(&chars, i + 2, "**") {
                let inner: String = chars[i + 2..end].iter().collect();
                out.push_str("<strong>");
                out.push_str(&inline(&inner));
                out.push_str("</strong>");
                i = end + 2;
                $index += 1;
                continue;
            }
        }

        if c == '*' {
            if let Some(end) = find_char(&chars, i + 1, '*') {
                let inner: String = chars[i + 1..end].iter().collect();
                out.push_str("<em>");
                out.push_str(&inline(&inner));
                out.push_str("</em>");
                i = end + 1;
                $index += 1;
                continue;
            }
        }

        if c == '[' {
            if let Some(close) = find_char(&chars, i + 1, ']') {
                if close + 1 < chars.len() && chars[close + 1] == '(' {
                    if let Some(end) = find_char(&chars, close + 2, ')') {
                        let label: String = chars[i + 1..close].iter().collect();
                        let url: String = chars[close + 2..end].iter().collect();
                        out.push_str(&format!(
                            "<a href=\"{}\" rel=\"noopener\">{}</a>",
                            esc(&url),
                            inline(&label)
                        ));
                        i = end + 1;
                        $index += 1;
                        continue;
                    }
                }
            }
        }

        let mut buffer = [0u8; 4];
        out.push_str(&esc(c.encode_utf8(&mut buffer)));
        i += 1;
    }

    out
}

fn find_char(chars: &[char], from: usize, needle: char) -> Option<usize> {
    (from..chars.len()).find(|&i| chars[i] == needle)
}

fn find_seq(chars: &[char], from: usize, needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    if needle.is_empty() || from >= chars.len() {
        return None;
    }
    (from..=chars.len().saturating_sub(needle.len())).find(|&i| chars[i..i + needle.len()] == needle[..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sirali_liste_kaydirmis_satirlarda_surekli_numaralanir() {
        let html = markdown_to_html(
            "1. `is_moving` — yön hareket eden bir yön mü? `None` için `false`, diğerleri için\n   `true`.\n2. `is_opposite` — tersi mi?\n3. `dx` — yatay eksen.\n4. `dy` — dikey eksen.\n",
        );
        // Tek bir <ol> ve dört madde olmalı; numaralandırma tarayıcıda.
        assert_eq!(html.matches("<ol>").count(), 1);
        assert_eq!(html.matches("<li>").count(), 4);
        assert_eq!(html.matches("</ol>").count(), 1);
        // Devam satırı ayrı bir paragraf olmamalı.
        assert!(!html.contains("<p>`true`.</p>"));
        assert!(html.contains("diğerleri için <code>true</code>."));
    }

    #[test]
    fn madde_isaretli_liste_kaydirmis_satirlari_birlestirir() {
        let html = markdown_to_html(
            "* `Debug`, `Clone`, `Copy`, `PartialEq`,\n  `Eq`, `Hash`, `Default`.\n* `matches!` makrosu.\n",
        );
        assert_eq!(html.matches("<ul>").count(), 1);
        assert_eq!(html.matches("<li>").count(), 2);
        assert!(!html.contains("<p>`Eq`"));
    }

    #[test]
    fn liste_sonrasi_paragraf_listeyi_kapatir() {
        let html = markdown_to_html("* bir madde\n\nYeni paragraf.\n");
        assert!(html.contains("</ul>\n<p>Yeni paragraf.</p>"));
    }

    #[test]
    fn farkli_liste_tipi_yeni_liste_baslatir() {
        let html = markdown_to_html("* madde\n\n1. numarali madde\n");
        assert_eq!(html.matches("<ul>").count(), 1);
        assert_eq!(html.matches("<ol>").count(), 1);
    }

    #[test]
    fn kod_bloku_icerigi_escape_edilir() {
        let html = markdown_to_html("```rust\nfn main() { let x = \"<b>\"; }\n```\n");
        assert!(html.contains("<pre><code class=\"language-rust\">"));
        assert!(html.contains("&lt;b&gt;"));
    }

    #[test]
    fn baslik_dizeni_kaldirilir() {
        assert_eq!(
            strip_leading_heading("# Bölüm 1 — Yönler\n\nGiriş metni.\n"),
            "Giriş metni.\n"
        );
    }

    #[test]
    fn basligi_olmayan_metin_bozulmaz() {
        let source = "Giriş metni.\n";
        assert_eq!(strip_leading_heading(source), source);
    }
}
