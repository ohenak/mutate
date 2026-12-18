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
                        source.replace("int prior", "Object prior")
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

fn write_plan_and_source(
    dir: &std::path::Path,
    lang: &str,
    source: &str,
    function: &str,
    rules: serde_json::Value,
) -> std::path::PathBuf {
    let (module, runner) = if lang == "java" {
        ("src/main/java/shop/Target.java", "maven-junit")
    } else {
        ("src/target.ts", "vitest")
    };
    let module_path = dir.join(module);
    std::fs::create_dir_all(module_path.parent().unwrap()).unwrap();
    std::fs::write(&module_path, source).unwrap();
    let plan = serde_json::json!({
        "version": 1,
        "language": lang,
        "module": module,
        "function": function,
        "runner": runner,
        "timeout_seconds": 30,
        "policy": { "critical": 100, "high": 100, "normal": 80 },
        "rules": rules
    });
    let plan_path = dir.join("rules.json");
    std::fs::write(&plan_path, serde_json::to_string(&plan).unwrap()).unwrap();
    plan_path
}

#[test]
fn accepts_arbitrary_parameter_counts_and_supported_types() {
    // Java: 0, 1, 2, and 4 parameters with final modifier, long, double, boolean, String.
    let java_cases = [
        (
            "package shop; public class Target { public static int ping() { return 1; } }",
            "shop.Target.ping",
            serde_json::json!([{
                "id": "T-01",
                "severity": "critical",
                "before": "return 1;",
                "after": "return 0;",
                "args": [],
                "expected": 1,
                "approved": true,
                "operator": "replace_return"
            }]),
        ),
        (
            "package shop; public class Target { public static boolean check(final String code) { return code == \"ok\"; } }",
            "shop.Target.check",
            serde_json::json!([{
                "id": "T-02",
                "severity": "high",
                "before": "code == \"ok\"",
                "after": "code != \"ok\"",
                "args": ["ok"],
                "expected": true,
                "approved": true,
                "operator": "negate_condition"
            }]),
        ),
        (
            "package shop; public class Target { public static double total(long units, final double rate) { return units * rate; } }",
            "shop.Target.total",
            serde_json::json!([{
                "id": "T-03",
                "severity": "normal",
                "before": "units * rate",
                "after": "units / rate",
                "args": [5000000000i64, 2.5],
                "expected": 12500000000.0,
                "approved": true,
                "operator": "swap_arithmetic"
            }]),
        ),
        (
            "package shop; public class Target { public static String label(int a, long b, double c, boolean d) { if (d && a > 0) { return \"yes\"; } return \"no\"; } }",
            "shop.Target.label",
            serde_json::json!([{
                "id": "T-04",
                "severity": "critical",
                "before": "d && a > 0",
                "after": "d || a > 0",
                "args": [1, 2, 3.5, true],
                "expected": "yes",
                "approved": true,
                "operator": "swap_logical"
            }]),
        ),
    ];
    for (idx, (src, func, rules)) in java_cases.iter().enumerate() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_plan_and_source(dir.path(), "java", src, func, rules.clone());
        let res = rulemut::validate(&path).unwrap_or_else(|e| panic!("java case {idx}: {e}"));
        assert_eq!(res["rule_count"], 1);
    }

    // TypeScript: 0, 1, 2, and 4 parameters with number, boolean, string.
    let ts_cases = [
        (
            "export function ping(): number { return 1; }",
            "ping",
            serde_json::json!([{
                "id": "TS-01",
                "severity": "critical",
                "before": "return 1;",
                "after": "return 0;",
                "args": [],
                "expected": 1,
                "approved": true,
                "operator": "replace_return"
            }]),
        ),
        (
            "export function greet(name: string): string { return name; }",
            "greet",
            serde_json::json!([{
                "id": "TS-02",
                "severity": "high",
                "before": "return name;",
                "after": "return \"anon\";",
                "args": ["Ada"],
                "expected": "Ada",
                "approved": true,
                "operator": "replace_return"
            }]),
        ),
        (
            "export function ok(a: number, b: boolean): boolean { return a === 1 && b; }",
            "ok",
            serde_json::json!([{
                "id": "TS-03",
                "severity": "normal",
                "before": "a === 1",
                "after": "a !== 1",
                "args": [1, true],
                "expected": true,
                "approved": true,
                "operator": "negate_condition"
            }]),
        ),
        (
            "export function calc(a: number, b: number, c: boolean, d: string): number { if (c) { return a + b; } return 0; }",
            "calc",
            serde_json::json!([{
                "id": "TS-04",
                "severity": "critical",
                "before": "a + b",
                "after": "b",
                "args": [10.5, 2, true, "x"],
                "expected": 12.5,
                "approved": true,
                "operator": "omit_term"
            }]),
        ),
    ];
    for (idx, (src, func, rules)) in ts_cases.iter().enumerate() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_plan_and_source(dir.path(), "typescript", src, func, rules.clone());
        let res = rulemut::validate(&path).unwrap_or_else(|e| panic!("ts case {idx}: {e}"));
        assert_eq!(res["rule_count"], 1);
    }
}

#[test]
fn rejects_unsupported_signatures_and_argument_mismatches() {
    let java_bad = [
        ("object_param", "package shop; public class Target { public static int f(Object x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("object_ret", "package shop; public class Target { public static Object f(int x) { return null; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("spread_param", "package shop; public class Target { public static int f(int... x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("array_param", "package shop; public class Target { public static int f(int[] x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("c_array_param", "package shop; public class Target { public static int f(int x[]) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("generic_method", "package shop; public class Target { public static <T> int f(int x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("extra_modifier", "package shop; public class Target { public static synchronized int f(int x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("bad_param_mod", "package shop; public class Target { public static int f(volatile int x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("arg_count", "package shop; public class Target { public static int f(int x, int y) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("int_gets_float", "package shop; public class Target { public static int f(int x) { return 1; } }", serde_json::json!([1.5]), serde_json::json!(1)),
        ("int_overflow", "package shop; public class Target { public static int f(int x) { return 1; } }", serde_json::json!([3000000000i64]), serde_json::json!(1)),
        ("bool_gets_int", "package shop; public class Target { public static int f(boolean x) { return 1; } }", serde_json::json!([1]), serde_json::json!(1)),
        ("str_gets_bool", "package shop; public class Target { public static int f(String x) { return 1; } }", serde_json::json!([true]), serde_json::json!(1)),
        ("arg_null", "package shop; public class Target { public static int f(String x) { return 1; } }", serde_json::json!([null]), serde_json::json!(1)),
        ("arg_array", "package shop; public class Target { public static int f(String x) { return 1; } }", serde_json::json!([[]]), serde_json::json!(1)),
        ("arg_object", "package shop; public class Target { public static int f(String x) { return 1; } }", serde_json::json!([{}]), serde_json::json!(1)),
        ("ret_mismatch", "package shop; public class Target { public static int f(int x) { return 1; } }", serde_json::json!([1]), serde_json::json!("bad")),
    ];
    for (label, src, args, expected) in java_bad {
        let dir = tempfile::tempdir().unwrap();
        let rules = serde_json::json!([{
            "id": "B-01",
            "severity": "critical",
            "before": "return 1;",
            "after": "return 0;",
            "args": args,
            "expected": expected,
            "approved": true,
            "operator": "replace_return"
        }]);
        let path = write_plan_and_source(dir.path(), "java", src, "shop.Target.f", rules);
        let err = rulemut::validate(&path).expect_err(&format!("java {label}"));
        assert_eq!(err.exit_code, 2, "java {label}");
    }

    let ts_bad = [
        (
            "variadic",
            "export function f(...x: number[]): number { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "optional",
            "export function f(x?: number): number { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "default_val",
            "export function f(x: number = 1): number { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "async_fn",
            "export async function f(x: number): Promise<number> { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "generator",
            "export function* f(x: number): Generator<number> { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "generic",
            "export function f<T>(x: number): number { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "array_type",
            "export function f(x: number[]): number { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "any_type",
            "export function f(x: any): number { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "void_ret",
            "export function f(x: number): void { return 1; }",
            serde_json::json!([1]),
            serde_json::json!(1),
        ),
        (
            "arg_mismatch",
            "export function f(x: number): number { return 1; }",
            serde_json::json!(["1"]),
            serde_json::json!(1),
        ),
    ];
    for (label, src, args, expected) in ts_bad {
        let dir = tempfile::tempdir().unwrap();
        let rules = serde_json::json!([{
            "id": "TS-99",
            "severity": "critical",
            "before": "return 1;",
            "after": "return 0;",
            "args": args,
            "expected": expected,
            "approved": true,
            "operator": "replace_return"
        }]);
        let path = write_plan_and_source(dir.path(), "typescript", src, "f", rules);
        let err = rulemut::validate(&path).expect_err(&format!("ts {label}"));
        assert_eq!(err.exit_code, 2, "ts {label}");
    }
}

#[test]
fn validates_all_seven_operators_positive_and_negative() {
    let java_src = r#"package shop;
public class Target {
    public static int eval(int a, int b, boolean flag, String name) {
        int unused = 5;
        int total = a + b;
        int diff = a - b;
        int scaled = a * b;
        int mod = a % b;
        boolean both = flag && a == b;
        if (flag && a > 0) {
            int bonus = 5;
            if (a < b) {
                return bonus;
            }
        }
        if (a <= b) {
            return total;
        }
        if (!flag) {
            return diff;
        }
        if (name.equals("x")) {
            return mod;
        }
        return scaled;
    }
}"#;
    let positive_rules = [
        ("omit_term_plus_left", "omit_term", "a + b", "a"),
        ("omit_term_plus_right", "omit_term", "a + b", "b"),
        ("omit_term_minus_left", "omit_term", "a - b", "a"),
        ("boundary_lt", "boundary", "a < b", "a <= b"),
        ("boundary_le", "boundary", "a <= b", "a < b"),
        (
            "replace_return_enclosing_local",
            "replace_return",
            "return bonus;",
            "return total;",
        ),
        (
            "replace_return_literal",
            "replace_return",
            "return scaled;",
            "return 0;",
        ),
        ("negate_eq", "negate_condition", "a == b", "a != b"),
        ("negate_lt", "negate_condition", "a < b", "a >= b"),
        ("negate_le", "negate_condition", "a <= b", "a > b"),
        ("negate_not_expr", "negate_condition", "!flag", "flag"),
        ("swap_arith_plus", "swap_arithmetic", "a + b", "a - b"),
        ("swap_arith_minus", "swap_arithmetic", "a - b", "a + b"),
        ("swap_arith_mul", "swap_arithmetic", "a * b", "a / b"),
        ("swap_arith_mod_mul", "swap_arithmetic", "a % b", "a * b"),
        ("swap_arith_mod_div", "swap_arithmetic", "a % b", "a / b"),
        (
            "swap_logical_and",
            "swap_logical",
            "flag && a == b",
            "flag || a == b",
        ),
        (
            "remove_cond_true",
            "remove_conditional",
            "flag && a > 0",
            "true",
        ),
        ("remove_cond_false", "remove_conditional", "a < b", "false"),
    ];
    for (label, op, before, after) in positive_rules {
        let dir = tempfile::tempdir().unwrap();
        let rules = serde_json::json!([{
            "id": "OP-01",
            "severity": "critical",
            "before": before,
            "after": after,
            "args": [1, 2, true, "x"],
            "expected": 0,
            "approved": true,
            "operator": op
        }]);
        let path = write_plan_and_source(dir.path(), "java", java_src, "shop.Target.eval", rules);
        rulemut::validate(&path).unwrap_or_else(|e| panic!("{label}: {e}"));
    }

    let negative_rules = [
        ("omit_minus_right", "omit_term", "a - b", "b"),
        ("omit_mul", "omit_term", "a * b", "a"),
        ("boundary_wrong_pair", "boundary", "a < b", "a >= b"),
        ("boundary_flip", "boundary", "a < b", "a > b"),
        (
            "replace_return_bad_lit",
            "replace_return",
            "return scaled;",
            "return 1.5;",
        ),
        ("negate_num_lit", "negate_condition", "5", "!5"),
        ("negate_str_lit", "negate_condition", "\"x\"", "!\"x\""),
        ("negate_decl_name", "negate_condition", "unused", "!unused"),
        (
            "negate_callee_name",
            "negate_condition",
            "equals",
            "!equals",
        ),
        ("swap_mul_to_mod", "swap_arithmetic", "a * b", "a % b"),
        (
            "swap_logical_bad",
            "swap_logical",
            "flag && a == b",
            "flag == a == b",
        ),
        (
            "remove_cond_standalone",
            "remove_conditional",
            "flag && a == b",
            "true",
        ),
        (
            "remove_cond_parens",
            "remove_conditional",
            "(flag && a > 0)",
            "true",
        ),
    ];
    for (label, op, before, after) in negative_rules {
        let dir = tempfile::tempdir().unwrap();
        let rules = serde_json::json!([{
            "id": "OP-02",
            "severity": "critical",
            "before": before,
            "after": after,
            "args": [1, 2, true, "x"],
            "expected": 0,
            "approved": true,
            "operator": op
        }]);
        let path = write_plan_and_source(dir.path(), "java", java_src, "shop.Target.eval", rules);
        let err = rulemut::validate(&path).expect_err(&format!("expected failure for {label}"));
        assert_eq!(err.exit_code, 2, "{label}");
    }

    // TypeScript property name must not be negated as a standalone expression.
    let ts_src = "export function check(o: boolean): boolean { const obj = { prop: o }; if (obj.prop) { return true; } return false; }";
    let dir = tempfile::tempdir().unwrap();
    let rules = serde_json::json!([{
        "id": "OP-03",
        "severity": "critical",
        "before": "prop",
        "after": "!prop",
        "args": [true],
        "expected": true,
        "approved": true,
        "operator": "negate_condition"
    }]);
    let path = write_plan_and_source(dir.path(), "typescript", ts_src, "check", rules);
    assert_eq!(rulemut::validate(&path).unwrap_err().exit_code, 2);
}

#[test]
fn validates_exception_expected_and_rejects_malformed_expected() {
    let java_src = "package shop; public class Target { public static int f(int x) { if (x < 0) throw new IllegalArgumentException(\"neg\"); return x; } }";
    let dir = tempfile::tempdir().unwrap();
    let valid = write_plan_and_source(
        dir.path(),
        "java",
        java_src,
        "shop.Target.f",
        serde_json::json!([{
            "id": "EX-01",
            "severity": "critical",
            "before": "x < 0",
            "after": "x <= 0",
            "args": [-1],
            "expected": { "exception": "java.lang.IllegalArgumentException", "message": "neg" },
            "approved": true,
            "operator": "boundary"
        }]),
    );
    assert!(rulemut::validate(&valid).is_ok());

    let bad_expected = [
        serde_json::json!({ "exception": "IllegalArgumentException" }),
        serde_json::json!({ "exception": "IllegalArgumentException", "message": "neg", "extra": 1 }),
        serde_json::json!({ "exception": "", "message": "neg" }),
        serde_json::json!({ "exception": "Bad;Type", "message": "neg" }),
        serde_json::json!({ "exception": "a..b", "message": "neg" }),
        serde_json::json!({ "exception": "IllegalArgumentException", "message": 123 }),
        serde_json::json!(null),
        serde_json::json!([]),
    ];
    for (idx, exp) in bad_expected.into_iter().enumerate() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_plan_and_source(
            dir.path(),
            "java",
            java_src,
            "shop.Target.f",
            serde_json::json!([{
                "id": "EX-02",
                "severity": "critical",
                "before": "x < 0",
                "after": "x <= 0",
                "args": [-1],
                "expected": exp,
                "approved": true,
                "operator": "boundary"
            }]),
        );
        assert_eq!(
            rulemut::validate(&path).unwrap_err().exit_code,
            2,
            "bad expected {idx}"
        );
    }

    // TypeScript rejects dotted Java exception names.
    let ts_dir = tempfile::tempdir().unwrap();
    let ts_path = write_plan_and_source(
        ts_dir.path(),
        "typescript",
        "export function f(x: number): number { if (x < 0) throw new RangeError('neg'); return x; }",
        "f",
        serde_json::json!([{
            "id": "EX-03",
            "severity": "critical",
            "before": "x < 0",
            "after": "x <= 0",
            "args": [-1],
            "expected": { "exception": "java.lang.IllegalArgumentException", "message": "neg" },
            "approved": true,
            "operator": "boundary"
        }]),
    );
    assert_eq!(rulemut::validate(&ts_path).unwrap_err().exit_code, 2);
}

#[test]
fn validate_rule_json_handles_all_operators_and_approvals() {
    let valid_rules = [
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"a","args":[10,true,"ok",1.5],"expected":"limit","approved":false,"operator":"omit_term"}),
        serde_json::json!({"id":"R-02","severity":"high","before":"a + b","after":"b","args":[],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-03","severity":"normal","before":"a <= b","after":"a < b","args":[1],"expected":true,"approved":false,"operator":"boundary"}),
        serde_json::json!({"id":"R-04","severity":"critical","before":"return x;","after":"return \"done\";","args":["x"],"expected":"done","approved":true,"operator":"replace_return"}),
        serde_json::json!({"id":"R-05","severity":"high","before":"a === b","after":"a !== b","args":[1,2],"expected":{"exception":"RangeError","message":"bad"},"approved":false,"operator":"negate_condition"}),
        serde_json::json!({"id":"R-06","severity":"normal","before":"true","after":"false","args":[],"expected":false,"approved":true,"operator":"negate_condition"}),
        serde_json::json!({"id":"R-07","severity":"critical","before":"flag","after":"!flag","args":[true],"expected":false,"approved":false,"operator":"negate_condition"}),
        serde_json::json!({"id":"R-08","severity":"high","before":"!flag","after":"flag","args":[false],"expected":true,"approved":true,"operator":"negate_condition"}),
        serde_json::json!({"id":"R-09","severity":"normal","before":"a % b","after":"a * b","args":[5,2],"expected":1,"approved":false,"operator":"swap_arithmetic"}),
        serde_json::json!({"id":"R-10","severity":"critical","before":"a && b","after":"a || b","args":[true,false],"expected":true,"approved":true,"operator":"swap_logical"}),
        serde_json::json!({"id":"R-11","severity":"high","before":"a > 0 && b < 10","after":"true","args":[1,2],"expected":1,"approved":false,"operator":"remove_conditional"}),
    ];
    for rule in valid_rules {
        rulemut::plan::validate_rule_json(&rule)
            .unwrap_or_else(|e| panic!("expected valid rule {}: {e}", rule["id"]));
    }

    let invalid_rules = [
        serde_json::json!({"id":"bad","severity":"critical","before":"a - b","after":"a","args":[],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"low","before":"a - b","after":"a","args":[],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"","after":"a","args":[],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a","after":"a","args":[],"expected":1,"approved":true,"operator":"negate_condition"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"a","args":[null],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"a","args":[{}],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"a","args":[],"expected":null,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"a","args":[],"expected":{"exception":"Bad Type","message":"x"},"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"b","args":[],"expected":1,"approved":true,"operator":"omit_term"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a < b","after":"a >= b","args":[],"expected":1,"approved":true,"operator":"boundary"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"return a;","after":"b","args":[],"expected":1,"approved":true,"operator":"replace_return"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"42","after":"!42","args":[],"expected":1,"approved":true,"operator":"negate_condition"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a * b","after":"a % b","args":[],"expected":1,"approved":true,"operator":"swap_arithmetic"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a && b","after":"a + b","args":[],"expected":1,"approved":true,"operator":"swap_logical"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a > 0","after":"1","args":[],"expected":1,"approved":true,"operator":"remove_conditional"}),
        serde_json::json!({"id":"R-01","severity":"critical","before":"a - b","after":"a","args":[],"expected":1,"approved":true,"operator":"omit_term","extra":1}),
    ];
    for (idx, rule) in invalid_rules.into_iter().enumerate() {
        assert!(
            rulemut::plan::validate_rule_json(&rule).is_err(),
            "expected invalid rule at index {idx}: {rule}"
        );
    }
}
