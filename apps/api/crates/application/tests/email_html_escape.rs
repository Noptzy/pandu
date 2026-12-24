use pandu_application::email::escape_html;

#[test]
fn the_five_dangerous_characters_become_entities() {
    assert_eq!(
        escape_html(r#"<a href="x" onclick='y'>&</a>"#),
        "&lt;a href=&quot;x&quot; onclick=&#39;y&#39;&gt;&amp;&lt;/a&gt;"
    );
}

#[test]
fn ordinary_indonesian_text_and_unicode_pass_through() {
    for text in [
        "Halo Rani, kopinya enak",
        "",
        "Ñandú ☕ 🍜",
        "Rp 15.000 / porsi",
    ] {
        assert_eq!(escape_html(text), text);
    }
}

#[test]
fn an_already_escaped_entity_is_escaped_again_so_it_shows_literally() {
    assert_eq!(escape_html("&amp;"), "&amp;amp;");
}

#[test]
fn a_script_tag_cannot_survive() {
    let escaped = escape_html("<script>alert(1)</script>");

    assert!(!escaped.contains('<') && !escaped.contains('>'));
}
