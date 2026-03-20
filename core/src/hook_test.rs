use crate::extractor::{MockTextExtractor, TextExtractor};

#[test]
fn test_mock_extractor_success() {
    let mut mock = MockTextExtractor::new();

    mock.expect_check_permissions()
        .times(1)
        .returning(|| Ok(()));

    mock.expect_extract_selected_text()
        .times(1)
        .returning(|| Ok("mocked selected text".to_string()));

    assert!(mock.check_permissions().is_ok());
    assert_eq!(
        mock.extract_selected_text().unwrap(),
        "mocked selected text"
    );
}

#[test]
fn test_mock_extractor_permission_denied() {
    let mut mock = MockTextExtractor::new();

    mock.expect_check_permissions()
        .times(1)
        .returning(|| Err("Permission denied".to_string()));

    mock.expect_prompt_permissions().times(1).returning(|| ());

    assert!(mock.check_permissions().is_err());
    mock.prompt_permissions();
}
