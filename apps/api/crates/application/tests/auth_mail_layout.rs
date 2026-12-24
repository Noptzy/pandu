use pandu_application::auth::mail::layout::{Button, Page, render};

fn paragraphs() -> Vec<String> {
    vec!["Satu".to_owned(), "Dua".to_owned()]
}

#[test]
fn renders_heading_paragraphs_button_and_footer_in_order() {
    let paragraphs = paragraphs();
    let html = render(&Page {
        heading: "Judul",
        paragraphs: &paragraphs,
        button: Some(Button {
            label: "Klik",
            url: "https://pandu.example/x",
        }),
        footer: "Kaki",
    });

    let positions: Vec<usize> = [
        "Judul",
        "Satu",
        "Dua",
        "href=\"https://pandu.example/x\"",
        "Klik",
        "Kaki",
    ]
    .iter()
    .map(|part| html.find(part).unwrap())
    .collect();
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("lang=\"id\""));
    assert!(html.trim_end().ends_with("</html>"));
}

#[test]
fn the_button_is_left_out_when_there_is_none() {
    let paragraphs = paragraphs();
    let html = render(&Page {
        heading: "Judul",
        paragraphs: &paragraphs,
        button: None,
        footer: "Kaki",
    });

    assert!(!html.contains("<a "));
}

#[test]
fn every_piece_of_text_is_escaped() {
    let paragraphs = vec!["<img src=x onerror=alert(1)>".to_owned()];
    let html = render(&Page {
        heading: "<b>Judul</b>",
        paragraphs: &paragraphs,
        button: Some(Button {
            label: "<i>Klik</i>",
            url: "https://pandu.example/?a=1&b=\"2\"",
        }),
        footer: "<u>Kaki</u>",
    });

    for raw in ["<b>", "<img", "<i>", "<u>"] {
        assert!(!html.contains(raw), "{raw}");
    }
    assert!(html.contains("a=1&amp;b=&quot;2&quot;"));
}

#[test]
fn no_paragraphs_still_gives_a_complete_page() {
    let html = render(&Page {
        heading: "Judul",
        paragraphs: &[],
        button: None,
        footer: "",
    });

    assert!(html.contains("<h1"));
    assert!(html.trim_end().ends_with("</html>"));
}
