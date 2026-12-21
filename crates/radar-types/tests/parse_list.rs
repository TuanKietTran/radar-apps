use radar_types::{parse_list, Health, Match, Opportunity, Overview, Proposal, Submission};

#[test]
fn bare_array_and_defaults() {
    let rows: Vec<Opportunity> =
        parse_list(r#"[{"id":"1","title":"Dev","score":0.5,"extra":true}]"#).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Dev");
    assert_eq!(rows[0].score, Some(0.5));
    assert_eq!(rows[0].company, "");
    assert_eq!(rows[0].status, "");
}

#[test]
fn every_wrapper_key() {
    for key in [
        "items",
        "results",
        "data",
        "opportunities",
        "matches",
        "proposals",
        "submissions",
    ] {
        let body = format!(r#"{{"{key}":[{{"id":"7"}}]}}"#);
        let rows: Vec<Match> = parse_list(&body).unwrap();
        assert_eq!(rows[0].id, "7", "wrapper {key}");
    }
}

#[test]
fn empty_and_invalid() {
    assert!(parse_list::<Proposal>("[]").unwrap().is_empty());
    assert!(parse_list::<Submission>(r#"{"items":[]}"#)
        .unwrap()
        .is_empty());
    assert!(parse_list::<Opportunity>("not json").is_err());
    assert!(parse_list::<Opportunity>(r#"{"nope":[]}"#).is_err());
    assert!(parse_list::<Opportunity>(r#"{"items":{"id":"1"}}"#).is_err());
}

#[test]
fn defaults_are_empty() {
    assert_eq!(Health::default().status, "");
    assert_eq!(Overview::default().opportunities, None);
    assert_eq!(Match::default().score, None);
}
