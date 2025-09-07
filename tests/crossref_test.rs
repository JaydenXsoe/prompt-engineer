use prompt_engineer::crossref;

#[test]
fn parse_targets_ok() {
    let t = crossref::parse_targets("ollama:gpt-oss:20b,openai:gpt-5").unwrap();
    assert_eq!(t.len(), 2);
    assert_eq!(t[0].0, "ollama");
}

