#[test]
fn rejects_missing_plan() {
    assert_eq!(
        rulemut::validate(std::path::Path::new("missing.json"))
            .unwrap_err()
            .exit_code,
        2
    );
}
#[test]
fn validates_both_framework_plans() {
    for lang in ["java", "typescript"] {
        let path = std::path::PathBuf::from("docs/engine/fixtures")
            .join(lang)
            .join("rules.json");
        let report = rulemut::validate(&path).unwrap();
        assert_eq!(report["rule_count"], 3);
        assert_eq!(report["mutant_count"], 3);
    }
}
#[test]
fn rejects_scope_signature_and_unbound_return() {
    for lang in ["java", "typescript"] {
        let fixture = std::path::PathBuf::from("docs/engine/fixtures").join(lang);
        let base: serde_json::Value =
            serde_json::from_slice(&std::fs::read(fixture.join("rules.json")).unwrap()).unwrap();
        let original =
            std::fs::read_to_string(fixture.join(base["module"].as_str().unwrap())).unwrap();
        for case in [
            "scope",
            "visibility",
            "signature",
            "unknown_name",
            "conditional",
            "nested",
            "duplicate",
            "unknown_field",
            "unapproved",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let mut plan = base.clone();
            let mut source = original.clone();
            match case {
                "scope" => plan["function"] = serde_json::json!("Wrong.refund"),
                "visibility" => {
                    source = if lang == "java" {
                        source.replace("public static", "private static")
                    } else {
                        source.replace("export ", "")
                    }
                }
                "signature" => {
                    source = if lang == "java" {
                        source.replace("int prior", "long prior")
                    } else {
                        source.replace("prior: number", "prior: string")
                    }
                }
                "unknown_name" => plan["rules"][2]["after"] = serde_json::json!("return remain;"),
                "conditional" => {
                    plan["rules"][2]["after"] = serde_json::json!("return alt;");
                    source = source.replace(
                        "return requested;",
                        if lang == "java" {
                            "if(requested > 1){int alt = 1;} return requested;"
                        } else {
                            "if(requested > 1){let alt = 1;} return requested;"
                        },
                    );
                }
                "nested" => {
                    source = if lang == "java" {
                        source.replace(
                            "public static int refund",
                            "class Inner { public static int refund",
                        ) + "}"
                    } else {
                        format!("function outer(){{{}}}", source.replace("export ", ""))
                    }
                }
                "unknown_field" => plan["unexpected"] = serde_json::json!(1),
                "unapproved" => plan["rules"][0]["approved"] = serde_json::json!(false),
                _ => {}
            }
            let module = dir.path().join(plan["module"].as_str().unwrap());
            std::fs::create_dir_all(module.parent().unwrap()).unwrap();
            std::fs::write(module, source).unwrap();
            let mut json = serde_json::to_string(&plan).unwrap();
            if case == "duplicate" {
                json = json.replacen('{', "{\"version\":1,", 1)
            }
            let path = dir.path().join("rules.json");
            std::fs::write(&path, json).unwrap();
            assert_eq!(
                rulemut::validate(&path)
                    .expect_err(&format!("{lang} {case}"))
                    .exit_code,
                2,
                "{lang} {case}"
            );
        }
    }
}
