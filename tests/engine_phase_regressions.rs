use std::{fs, path::Path};
fn fixture(language: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("project");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/engine/fixtures")
        .join(language);
    assert!(std::process::Command::new("cp")
        .arg("-R")
        .arg(source)
        .arg(&root)
        .status()
        .unwrap()
        .success());
    if language == "typescript" && !root.join("node_modules/vitest").exists() {
        let deps = std::env::var_os("RULEMUT_TEST_NODE_MODULES")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/typescript/node_modules")
            });
        assert!(std::process::Command::new("cp")
            .arg("-R")
            .arg(deps)
            .arg(root.join("node_modules"))
            .status()
            .unwrap()
            .success());
    }
    d
}
#[test]
fn invalid_plan_reports_both_modes() {
    let d = tempfile::tempdir().unwrap();
    let plan = d.path().join("rules.json");
    fs::write(&plan, "{").unwrap();
    for mode in ["run", "improve"] {
        let out = d.path().join(mode);
        let error = if mode == "run" {
            rulemut::run(&plan, &out)
        } else {
            rulemut::improve(&plan, &out)
        }
        .unwrap_err();
        assert_eq!(error.exit_code, 2);
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(out.join("report.json")).unwrap()).unwrap();
        assert_eq!(report["mode"], mode);
        assert_eq!(report["verdict"], "INVALID");
        assert_eq!(report["errors"][0]["code"], error.code);
    }
}
#[test]
fn java_hook_is_not_call_failure() {
    let d = fixture("java");
    let root = d.path().join("project");
    let source = root.join("src/test/java/shop/RefundTest.java");
    fs::write(&source,"package shop; import org.junit.jupiter.api.*; import static org.junit.jupiter.api.Assertions.*; class RefundTest { @BeforeEach void prepare() { assertThrows(IllegalArgumentException.class, () -> Refund.refund(10000,7000,3001)); } @Test void fullBalance() { assertEquals(10000, Refund.refund(10000,0,10000)); } }").unwrap();
    let p = rulemut::plan::load(&root.join("rules.json")).unwrap();
    let original = fs::read_to_string(root.join(&p.plan.module)).unwrap();
    let mutated = original.replace("requested > remaining", "requested > captured");
    assert_ne!(original, mutated);
    fs::write(root.join(&p.plan.module), mutated).unwrap();
    let (suite, _) = rulemut::adapters::suite(&root, &p.plan).unwrap();
    assert!(!suite.complete);
    fs::write(&source,"package shop; import org.junit.jupiter.api.*; import static org.junit.jupiter.api.Assertions.*; class RefundTest { @Test void fullBalance() { assertThrows(IllegalArgumentException.class, () -> Refund.refund(10000,7000,3001)); } }").unwrap();
    let (suite, _) = rulemut::adapters::suite(&root, &p.plan).unwrap();
    assert!(suite.complete, "{:?}", suite);
    assert!(suite.tests.values().any(|s| s == "FAIL"));
}
#[test]
fn duplicate_names_in_different_files_are_distinct() {
    let d = fixture("typescript");
    let root = d.path().join("project");
    fs::copy(
        root.join("src/refund.test.ts"),
        root.join("src/second.test.ts"),
    )
    .unwrap();
    let p = rulemut::plan::load(&root.join("rules.json")).unwrap();
    let (suite, _) = rulemut::adapters::suite(&root, &p.plan).unwrap();
    assert!(suite.complete);
    assert_eq!(suite.tests.len(), 2);
    assert!(suite
        .tests
        .keys()
        .all(|id| !id.contains(root.to_str().unwrap())));
}
#[test]
fn repeated_suite_observations_do_not_share_written_files() {
    let d = fixture("typescript");
    let root = d.path().join("project");
    fs::write(root.join("src/refund.test.ts"), "import { test, expect } from 'vitest'; import { existsSync, writeFileSync } from 'node:fs'; test('fresh observation', () => { expect(existsSync('observation-marker')).toBe(false); writeFileSync('observation-marker', 'seen'); });").unwrap();
    let p = rulemut::plan::load(&root.join("rules.json")).unwrap();
    for _ in 0..2 {
        let (suite, _) = rulemut::adapters::suite(&root, &p.plan).unwrap();
        assert!(suite.complete);
        assert!(suite.tests.values().all(|status| status == "PASS"));
        assert!(!root.join("observation-marker").exists());
    }
}
