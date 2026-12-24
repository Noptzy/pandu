use pandu_application::paging::{COUNT_CAP, MAX_OFFSET, PageError, PageRequest};

#[test]
fn the_first_page_of_ten_is_the_default() {
    let page = PageRequest::new(None, None).unwrap();

    assert_eq!((page.offset(), page.size()), (0, 10));
}

#[test]
fn page_zero_and_unlisted_sizes_are_refused() {
    assert_eq!(PageRequest::new(Some(0), None), Err(PageError::Page));
    for size in [0, 1, 15, 500, 1_000, u32::MAX] {
        assert_eq!(
            PageRequest::new(None, Some(size)),
            Err(PageError::Size),
            "{size}"
        );
    }
}

#[test]
fn jumps_stop_at_ten_thousand_rows_without_overflowing() {
    let last = u32::try_from(MAX_OFFSET / 100).unwrap() + 1;

    assert!(PageRequest::new(Some(last), Some(100)).is_ok());
    assert_eq!(
        PageRequest::new(Some(last + 1), Some(100)),
        Err(PageError::TooDeep)
    );
    assert_eq!(
        PageRequest::new(Some(u32::MAX), Some(100)),
        Err(PageError::TooDeep)
    );
}

#[test]
fn a_capped_count_is_reported_as_not_exact() {
    let page = PageRequest::new(None, Some(100)).unwrap();

    let capped = page.info(COUNT_CAP, true);
    let exact = page.info(101, true);
    let nothing = page.info(0, false);

    assert!(!capped.is_total_exact);
    assert_eq!((capped.total_items, capped.total_pages), (10_000, 100));
    assert!(exact.is_total_exact);
    assert_eq!((exact.total_items, exact.total_pages), (101, 2));
    assert_eq!((nothing.total_items, nothing.total_pages), (0, 0));
}
