//! Boundary rules must generate a check at the limit and one step past the limit.
use serde_json::json;
use std::{fs, path::Path, process::Command};

#[test]
fn improve_boundary_rule_checks_limit_and_one_step_past() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    fs::create_dir_all(root.join("src/main/java/shop")).unwrap();
    fs::create_dir_all(root.join("src/test/java/shop")).unwrap();
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/engine/fixtures/java/pom.xml"),
        root.join("pom.xml"),
    )
    .unwrap();
    fs::write(
        root.join("src/main/java/shop/Clip.java"),
        r#"package shop;
public class Clip {
    public static String clip(String s) {
        if (s.length() > 255) {
            return s.substring(0, 252) + "...";
        }
        return s;
    }
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("src/test/java/shop/ClipTest.java"),
        r#"package shop;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
class ClipTest {
    @Test
    void keepsShortText() {
        assertEquals("ab", Clip.clip("ab"));
    }
}
"#,
    )
    .unwrap();
    let at_limit = "a".repeat(255);
    let plan = json!({
        "version": 1,
        "language": "java",
        "module": "src/main/java/shop/Clip.java",
        "function": "shop.Clip.clip",
        "runner": "maven-junit",
        "timeout_seconds": 60,
        "policy": { "critical": 100, "high": 100, "normal": 80 },
        "rules": [
            {
                "id": "CL-01",
                "severity": "critical",
                "before": "s.length() > 255",
                "after": "s.length() >= 255",
                "args": [at_limit],
                "expected": at_limit,
                "approved": true,
                "operator": "boundary"
            }
        ]
    });
    let plan_path = root.join("rules.json");
    fs::write(&plan_path, serde_json::to_vec_pretty(&plan).unwrap()).unwrap();
    let out = dir.path().join("improve");
    let report = rulemut::improve(&plan_path, &out).unwrap();
    assert_eq!(report["exit_code"], 0, "{report}");
    let patch = fs::read_to_string(out.join("tests.patch")).unwrap();
    let past_limit = "a".repeat(256);
    assert!(
        patch.contains(&format!("clip(\"{at_limit}\")")),
        "generated tests must check length 255:\n{patch}"
    );
    assert!(
        patch.contains(&format!("clip(\"{past_limit}\")")),
        "generated tests must check length 256:\n{patch}"
    );
    assert!(Command::new("git")
        .args(["apply", "--check"])
        .arg(out.join("tests.patch"))
        .current_dir(&root)
        .status()
        .unwrap()
        .success());
}
