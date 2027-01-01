pub fn escape_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn extract_title_or_fallback(html: &str, fallback: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let (Some(s), Some(e)) = (lower.find("<title>"), lower.find("</title>")) {
        if s + 7 < e {
            let t = html[s + 7..e].trim();
            if !t.is_empty() {
                return t.to_string();
            }
        }
    }
    if let (Some(s), Some(e)) = (lower.find("<h1"), lower.find("</h1>")) {
        if let Some(gt) = lower[s..].find('>') {
            let start = s + gt + 1;
            if start < e {
                let t = html[start..e].trim();
                if !t.is_empty() {
                    return t.to_string();
                }
            }
        }
    }
    fallback.to_string()
}

/// Converts HTML fragment/document into clean EPUB3 XHTML5.
pub fn html_to_xhtml(raw_html: &str, title: &str) -> String {
    let body_content = extract_body(raw_html)
        .replace("&nbsp;", "&#160;")
        .replace("<br>", "<br/>")
        .replace("<BR>", "<br/>")
        .replace("<hr>", "<hr/>")
        .replace("<HR>", "<hr/>");

    let safe_title = escape_xml(title);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"en\">\n\
         <head>\n  \
           <meta charset=\"UTF-8\"/>\n  \
           <title>{safe_title}</title>\n  \
           <link rel=\"stylesheet\" type=\"text/css\" href=\"style.css\"/>\n\
         </head>\n\
         <body>\n{body_content}\n</body>\n</html>\n"
    )
}

fn extract_body(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let Some(bs) = lower.find("<body") {
        if let Some(gt) = lower[bs..].find('>') {
            let start = bs + gt + 1;
            if let Some(end) = lower.rfind("</body>") {
                if start <= end {
                    return html[start..end].trim().to_string();
                }
            }
        }
    }
    html.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_html_to_xhtml() {
        let xhtml = html_to_xhtml("<html><body><h1>Ch 1</h1><p>Hi&nbsp;all<br></p></body></html>", "Ch 1");
        assert!(xhtml.contains("xmlns=\"http://www.w3.org/1999/xhtml\""));
        assert!(xhtml.contains("&#160;"));
        assert!(xhtml.contains("<br/>"));
    }
}
