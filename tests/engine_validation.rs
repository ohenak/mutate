#[test]
fn rejects_missing_plan(){assert_eq!(rulemut::validate(std::path::Path::new("missing.json")).unwrap_err().exit_code,2);}
#[test]
fn validates_both_framework_plans(){
 for lang in ["java","typescript"] {
 let path=std::path::PathBuf::from("docs/engine/fixtures").join(lang).join("rules.json");
 let report=rulemut::validate(&path).unwrap();
 assert_eq!(report["rule_count"],3);assert_eq!(report["mutant_count"],3);
 }
}
