use crate::email::escape_html;

pub struct Button<'a> {
    pub label: &'a str,
    pub url: &'a str,
}

pub struct Page<'a> {
    pub heading: &'a str,
    pub paragraphs: &'a [String],
    pub button: Option<Button<'a>>,
    pub footer: &'a str,
}

pub const GREETING: &str = "Halo,";

const PAGE_START: &str = r#"<!doctype html>
<html lang="id">
<body style="margin:0;padding:24px;background:#fbf7f3;font-family:Arial,Helvetica,sans-serif;color:#2b2128">
<div style="max-width:480px;margin:0 auto;padding:28px;background:#ffffff;border-radius:12px">
<p style="margin:0 0 16px;font-size:18px;font-weight:bold;color:#5c3256">PANDU</p>"#;

const PAGE_END: &str = "</div>\n</body>\n</html>\n";

fn paragraph(text: &str) -> String {
    format!(
        "<p style=\"margin:0 0 16px;line-height:1.5\">{}</p>",
        escape_html(text)
    )
}

fn button(button: &Button<'_>) -> String {
    format!(
        "<p style=\"margin:0 0 16px\"><a href=\"{}\" style=\"display:inline-block;padding:12px 20px;background:#5c3256;color:#ffffff;border-radius:8px;text-decoration:none\">{}</a></p>",
        escape_html(button.url),
        escape_html(button.label)
    )
}

#[must_use]
pub fn render(page: &Page<'_>) -> String {
    let mut lines = vec![
        PAGE_START.to_owned(),
        format!(
            "<h1 style=\"margin:0 0 16px;font-size:20px\">{}</h1>",
            escape_html(page.heading)
        ),
    ];
    lines.extend(page.paragraphs.iter().map(|text| paragraph(text)));
    lines.extend(page.button.as_ref().map(button));
    lines.push(format!(
        "<p style=\"margin:16px 0 0;font-size:13px;line-height:1.5;color:#6b5d68\">{}</p>",
        escape_html(page.footer)
    ));
    lines.push(PAGE_END.to_owned());
    lines.join("\n")
}
