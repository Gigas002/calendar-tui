use super::Error;

#[test]
fn messages_name_what_went_wrong() {
    assert!(Error::NotATty.to_string().contains("not a terminal"));
    let err = Error::InvalidColor {
        key: "calendar.today".into(),
        value: "#zz".into(),
        reason: "expected hex digits",
    };
    assert!(err.to_string().contains("calendar.today"), "{err}");
    assert!(err.to_string().contains("\"#zz\""), "{err}");
}
