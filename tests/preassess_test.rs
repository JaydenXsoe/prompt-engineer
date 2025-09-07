use prompt_engineer::preassess;

#[test]
fn preassessment_has_core_sections() {
    let r = preassess::run_preassessment("Doc Agent", None);
    assert!(!r.objectives.is_empty());
    assert!(!r.required_datapoints.is_empty());
    assert!(!r.clarifying_questions.is_empty());
}

