use prompt_engineer::types::AgentSpec;

#[test]
fn parse_yaml_and_json() {
    let y = "name: A\ngoals: [g]\n";
    let s: AgentSpec = serde_yaml::from_str(y).unwrap();
    assert_eq!(s.name, "A");
    let j = "{\"name\":\"B\",\"goals\":[\"g\"]}";
    let s2: AgentSpec = serde_json::from_str(j).unwrap();
    assert_eq!(s2.name, "B");
}

