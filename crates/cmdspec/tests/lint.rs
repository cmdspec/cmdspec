//! The rules, one test each.
//!
//! Every test states a document and the code it must produce. A rule with no
//! test is a rule nobody checked.

use cmdspec::lint::{lint, Profile, Severity};
use cmdspec::load::load_text;

/// The codes the document produces.
fn codes(text: &str, profile: Profile) -> Vec<&'static str> {
    let loaded = load_text(text);
    lint(&loaded, profile)
        .into_iter()
        .map(|d| d.code)
        .collect()
}

/// The codes of the findings that fail the run.
fn errors(text: &str) -> Vec<&'static str> {
    let loaded = load_text(text);
    lint(&loaded, Profile::Cmdspec)
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| d.code)
        .collect()
}

const MINIMAL: &str = "\
<name>:
  en: demo
ls:
  <desc>:
    en: List things.
";

#[test]
fn a_minimal_document_conforms() {
    assert_eq!(errors(MINIMAL), Vec::<&str>::new());
}

#[test]
fn a_missing_name_is_an_error() {
    let text = "\
ls:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM002"));
}

#[test]
fn a_command_name_must_be_lowercase() {
    let text = "\
<name>: demo
List:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM001"));
}

#[test]
fn a_command_defined_twice_is_an_error() {
    let text = "\
<name>: demo
ls:
  <desc>:
    en: List things.
ls:
  <desc>:
    en: List things again.
";
    assert!(errors(text).contains(&"CM007"));
}

#[test]
fn an_alias_may_not_repeat_a_name() {
    let text = "\
<name>: demo
ls|list:
  <desc>:
    en: List things.
list:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM007"));
}

#[test]
fn an_option_needs_a_long_or_a_short_name() {
    let text = "\
<name>: demo
ls:
  <desc>:
    en: List things.
  --:
    <desc>:
      en: Not a name.
";
    assert!(errors(text).contains(&"CM009"));
}

#[test]
fn an_option_defined_twice_is_an_error() {
    let text = "\
<name>: demo
ls:
  <desc>:
    en: List things.
  --json:
    <desc>:
      en: JSON output.
  --json|-j:
    <desc>:
      en: JSON output.
";
    assert!(errors(text).contains(&"CM010"));
}

#[test]
fn arguments_are_numbered_from_one_without_gaps() {
    let text = "\
<name>: demo
add:
  <desc>:
    en: Add a thing.
  <2>:
    <desc>:
      en: The second argument.
";
    assert!(errors(text).contains(&"CM011"));
}

#[test]
fn a_category_must_list_commands() {
    let text = "\
<name>: demo
<subcmd:View>:
  - ls
  - nowhere
ls:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM015"));
}

#[test]
fn a_tldr_example_needs_a_command() {
    let text = "\
<name>: demo
<tldr>:
  - en: List things.
ls:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM014"));
}

#[test]
fn a_localized_text_needs_english() {
    let text = "\
<name>:
  cn: 演示
ls:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM013"));
}

#[test]
fn a_reference_must_be_a_reference() {
    let text = "\
<name>: demo
<ref>: \"not a reference\"
ls:
  <desc>:
    en: List things.
";
    assert!(errors(text).contains(&"CM017"));
}

#[test]
fn a_document_must_declare_a_command() {
    let text = "\
<name>: demo
";
    assert!(errors(text).contains(&"CM020"));
}

#[test]
fn an_unknown_field_of_a_command_is_an_error() {
    let text = "\
<name>: demo
ls:
  <desc>:
    en: List things.
  <nonsense>:
    en: What.
";
    assert!(errors(text).contains(&"CM018"));
}

#[test]
fn a_finding_points_at_its_line() {
    let text = "\
<name>: demo
ls:
  <desc>:
    en: List things.
  --:
    <desc>:
      en: Not a name.
";
    let loaded = load_text(text);
    let findings = lint(&loaded, Profile::Cmdspec);
    let finding = findings
        .iter()
        .find(|d| d.code == "CM009")
        .expect("a finding about the option name");
    assert_eq!(finding.span.line, 5);
}

#[test]
fn the_advise_profile_is_flat() {
    let text = "\
<name>: demo
ls:
  <desc>:
    en: List things.
  sub:
    more:
      <desc>:
        en: More things.
";
    let loaded = load_text(text);
    let findings = lint(&loaded, Profile::Advise);
    assert!(findings.iter().any(|d| d.code == "AP001"));
}

#[test]
fn the_advise_profile_keeps_internal_commands_in_dev() {
    let text = "\
<name>: demo
path_:
  <desc>:
    en: Print the path.
";
    let loaded = load_text(text);
    let findings = lint(&loaded, Profile::Advise);
    assert!(findings.iter().any(|d| d.code == "AP003"));
}

#[test]
fn the_advise_profile_accepts_its_own_reference_scheme() {
    let text = "\
<name>: demo
<ref>: \"x-cmd-advise://other/adv/index.yml\"
ls:
  <desc>:
    en: List things.
";
    let loaded = load_text(text);
    let findings = lint(&loaded, Profile::Advise);
    assert!(!findings.iter().any(|d| d.code == "AP002"));
}

#[test]
fn a_document_with_anchors_is_warned_about() {
    let text = "\
<name>: demo
common: &common
  en: List things.
ls:
  <desc>: *common
";
    let loaded = load_text(text);
    let findings = lint(&loaded, Profile::Cmdspec);
    assert!(findings.iter().any(|d| d.code == "CM028"));
}

#[test]
fn the_examples_conform() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("the repository root");
    for (name, profile) in [
        ("git.yml", Profile::Cmdspec),
        ("mymod.yml", Profile::Advise),
    ] {
        let path = root.join("examples").join(name);
        let text = std::fs::read_to_string(&path).expect("the example");
        let loaded = load_text(&text);
        let findings = lint(&loaded, profile);
        let errors: Vec<_> = findings
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "{name}: {errors:?}");
    }
}
