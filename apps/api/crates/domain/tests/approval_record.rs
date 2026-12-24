use pandu_domain::approval::{StatusFilter, UnknownStatusFilter};

#[test]
fn no_status_means_everything() {
    assert_eq!(StatusFilter::parse(None), Ok(StatusFilter::All));
}

#[test]
fn the_two_known_words_are_accepted() {
    assert_eq!(
        StatusFilter::parse(Some("pending")),
        Ok(StatusFilter::Pending)
    );
    assert_eq!(
        StatusFilter::parse(Some("decided")),
        Ok(StatusFilter::Decided)
    );
}

#[test]
fn anything_else_is_refused_without_guessing() {
    for raw in ["", " pending", "approved", "semua"] {
        assert_eq!(
            StatusFilter::parse(Some(raw)),
            Err(UnknownStatusFilter(raw.to_owned()))
        );
    }
}
