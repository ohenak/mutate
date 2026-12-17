use crate::{adapters, plan, workspace, EngineError};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
fn io(e: impl std::fmt::Display) -> EngineError {
    EngineError::new("EVIDENCE_ERROR", e.to_string(), 3)
}
pub fn run(path: &Path, out: &Path) -> Result<Value, EngineError> {
    let out = absolute_output(out)?;
    run_excluding(path, &out, &out)
}
fn load_with_error_report(
    path: &Path,
    out: &Path,
    mode: &str,
) -> Result<plan::Validated, EngineError> {
    match plan::load(path) {
        Ok(value) => Ok(value),
        Err(error) => {
            // Keep the original validation error, including when evidence cannot be written.
            if !out.exists() {
                let mut report = json!({"schema_version":1,"mode":mode,"verdict":"INVALID","exit_code":error.exit_code,"counts":null,"score":null,"rules":[],"mutants":[],"runs":[],"baseline":[],"policy":{},"inputs":{},"errors":[{"code":error.code,"message":error.message,"affected_id":null,"recovery":"Correct the plan and retry with a new output directory"}]});
                crate::evidence::sanitize_value(&mut report);
                if let Some(parent) = out.parent() {
                    if fs::create_dir_all(parent).is_ok() && fs::create_dir(out).is_ok() {
                        let _ = crate::evidence::write_json(&out.join("report.json"), &report);
                    }
                }
            }
            Err(error)
        }
    }
}
fn absolute_output(out: &Path) -> Result<std::path::PathBuf, EngineError> {
    let absolute = if out.is_absolute() {
        out.to_path_buf()
    } else {
        std::env::current_dir().map_err(io)?.join(out)
    };
    let mut normalized = std::path::PathBuf::new();
    for part in absolute.components() {
        match part {
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::CurDir => {}
            other => normalized.push(other.as_os_str()),
        }
    }
    let mut existing = normalized.as_path();
    let mut suffix = vec![];
    while !existing.exists() {
        suffix.push(
            existing
                .file_name()
                .ok_or_else(|| io("Invalid output path"))?
                .to_owned(),
        );
        existing = existing
            .parent()
            .ok_or_else(|| io("Invalid output parent"))?;
    }
    let mut resolved = existing.canonicalize().map_err(io)?;
    for part in suffix.into_iter().rev() {
        resolved.push(part)
    }
    Ok(resolved)
}
fn run_excluding(path: &Path, out: &Path, excluded: &Path) -> Result<Value, EngineError> {
    let v = load_with_error_report(path, out, "run")?;
    if out.exists() {
        return Err(EngineError::new(
            "OUTPUT_EXISTS",
            "Output directory already exists",
            2,
        ));
    }
    let before = workspace::snapshot_excluding(&v.root, Some(excluded))?;
    let temp = workspace::isolated_excluding(&v.root, Some(excluded))?;
    let root = temp.path();
    let p = &v.plan;
    let mut report = json!({"schema_version":1,"mode":"run","verdict":"INCOMPLETE","exit_code":3,"counts":null,"score":null,"rules":[],"mutants":[],"runs":[],"baseline":[],"policy":{"thresholds":{"critical":p.policy.critical,"high":p.policy.high,"normal":p.policy.normal}},"errors":[],"inputs":{"snapshot_before":before,"source_digest":plan::digest(v.source.as_bytes()),"plan_digest":plan::digest(&fs::read(path).map_err(io)?),"platform":std::env::consts::OS,"adapter":p.runner}});
    let mut versions = serde_json::Map::new();
    for (tool, args) in [
        ("rustc", vec!["--version"]),
        ("node", vec!["--version"]),
        ("java", vec!["-version"]),
        ("javac", vec!["-version"]),
        ("mvn", vec!["--version"]),
    ] {
        let result = workspace::execute(root, tool, &args, 10);
        versions.insert(
            tool.into(),
            match result {
                Ok(r) => json!(crate::evidence::sanitize(&format!(
                    "{}{}",
                    r.stdout, r.stderr
                ))),
                Err(_) => json!("unavailable"),
            },
        );
    }
    versions.insert("rulemut".into(), json!(env!("CARGO_PKG_VERSION")));
    versions.insert(
        "adapter".into(),
        json!(format!("{}:{}", p.runner, env!("CARGO_PKG_VERSION"))),
    );
    if p.language == "typescript" {
        for (name, args) in [
            (
                "typescript",
                vec!["node_modules/typescript/bin/tsc", "--version"],
            ),
            (
                "vitest",
                vec!["node_modules/vitest/vitest.mjs", "--version"],
            ),
        ] {
            versions.insert(
                name.into(),
                match workspace::execute(root, "node", &args, 10) {
                    Ok(r) => json!(crate::evidence::sanitize(&r.stdout)),
                    Err(_) => json!("unavailable"),
                },
            );
        }
    }
    report["inputs"]["versions"] = json!(versions);
    let test_snapshot: BTreeMap<_, _> = before
        .iter()
        .filter(|(path, _)| {
            path.contains("/test/") || path.contains(".test.") || path.contains(".spec.")
        })
        .collect();
    report["inputs"]["test_digest"] = json!(plan::digest(
        &serde_json::to_vec(&test_snapshot).map_err(io)?
    ));
    report["inputs"]["snapshot_digest"] =
        json!(plan::digest(&serde_json::to_vec(&before).map_err(io)?));
    let mut runs = vec![];
    let build = adapters::check(root, p)?;
    let mut early = build.status != Some(0) || build.timed_out;
    runs.push(json!({"stage":"baseline-build","process":build}));
    let mut baseline_ids = BTreeSet::new();
    if !early {
        let (a, ra) = adapters::suite(root, p)?;
        let (b, rb) = adapters::suite(root, p)?;
        early = !a.complete || a != b || a.tests.values().any(|s| s != "PASS");
        baseline_ids = a.tests.keys().cloned().collect();
        report["baseline"] = json!([a, b]);
        runs.push(json!({"stage":"baseline-1","process":ra}));
        runs.push(json!({"stage":"baseline-2","process":rb}));
    }
    if p.language == "java" {
        report["inputs"]["versions"]["junit_surefire"] = adapters::junit_versions(root);
    }
    let mut witness_original = BTreeMap::new();
    let mut mismatch = false;
    if !early {
        for rule in &p.rules {
            let (a, ra) = adapters::witness(root, p, rule)?;
            let (b, rb) = adapters::witness(root, p, rule)?;
            for process in ra.into_iter().chain(rb) {
                runs.push(json!({"stage":"original-witness","rule":rule.id,"process":process}));
            }
            if a.is_null() || a != b {
                early = true
            } else if a != rule.expected {
                mismatch = true
            }
            witness_original.insert(rule.id.clone(), a);
        }
    }
    let mut mutants = vec![];
    let mut rules = vec![];
    let mut killed = 0;
    let mut survived = 0;
    let mut incomplete = 0;
    if !early && !mismatch {
        let unique: BTreeMap<_, _> = v.changes.iter().map(|c| (&c.id, c)).collect();
        for (id, change) in unique {
            fs::write(root.join(&p.module), &change.source).map_err(io)?;
            let build = adapters::check(root, p)?;
            let built = build.status == Some(0) && !build.timed_out;
            runs.push(json!({"stage":"mutant-build","mutant":id,"process":build}));
            let links: Vec<_> = v.changes.iter().filter(|c| &c.id == id).collect();
            let mut witness_results = vec![];
            let mut confirmed = vec![];
            for link in &links {
                let rule = p.rules.iter().find(|r| r.id == link.rule_id).unwrap();
                let mut good = false;
                let mut observed = Value::Null;
                if built {
                    let (a, ra) = adapters::witness(root, p, rule)?;
                    let (b, rb) = adapters::witness(root, p, rule)?;
                    good = !a.is_null() && a == b && a != rule.expected;
                    observed = a;
                    for process in ra.into_iter().chain(rb) {
                        runs.push(json!({"stage":"mutant-witness","mutant":id,"rule":rule.id,"process":process}));
                    }
                }
                confirmed.push(good);
                witness_results.push(json!({"rule_id":rule.id,"original":witness_original[&rule.id],"mutant":observed,"confirmed":good}));
            }
            let mut verdict = "INCOMPLETE";
            let mut failing = vec![];
            if built && confirmed.iter().any(|x| *x) {
                let (a, ra) = adapters::suite(root, p)?;
                let (b, rb) = adapters::suite(root, p)?;
                if a.complete
                    && a == b
                    && a.tests.keys().cloned().collect::<BTreeSet<_>>() == baseline_ids
                {
                    failing = a
                        .tests
                        .iter()
                        .filter(|(_, s)| s.as_str() == "FAIL")
                        .map(|(id, _)| id.clone())
                        .collect();
                    verdict = if failing.is_empty() {
                        "SURVIVED"
                    } else {
                        "KILLED"
                    };
                }
                runs.push(json!({"stage":"mutant-suite-1","mutant":id,"process":ra}));
                runs.push(json!({"stage":"mutant-suite-2","mutant":id,"process":rb}));
            }
            match verdict {
                "KILLED" => killed += 1,
                "SURVIVED" => survived += 1,
                _ => {}
            }
            for (link, confirmed) in links.iter().zip(confirmed) {
                let rule = p.rules.iter().find(|r| r.id == link.rule_id).unwrap();
                let status = if !confirmed {
                    "UNCONFIRMED"
                } else {
                    match verdict {
                        "KILLED" => "PASS",
                        "SURVIVED" => "FAIL",
                        _ => "INCOMPLETE",
                    }
                };
                if matches!(status, "UNCONFIRMED" | "INCOMPLETE") {
                    incomplete += 1
                }
                rules.push(
                    json!({"id":rule.id,"severity":rule.severity,"status":status,"mutant_id":id}),
                );
            }
            mutants.push(json!({"id":id,"file":p.module,"byte_range":[change.start,change.end],"linked_rules":links.iter().map(|l|&l.rule_id).collect::<Vec<_>>(),"witness_results":witness_results,"verdict":verdict,"failing_test_ids":failing}));
        }
        report["counts"] =
            json!({"killed":killed,"survived":survived,"incomplete_links":incomplete});
        let mut pass = incomplete == 0;
        let mut groups = vec![];
        for (severity, threshold) in [
            ("critical", p.policy.critical),
            ("high", p.policy.high),
            ("normal", p.policy.normal),
        ] {
            let selected: Vec<_> = rules.iter().filter(|r| r["severity"] == severity).collect();
            let detected = selected.iter().filter(|r| r["status"] == "PASS").count();
            let complete = selected
                .iter()
                .all(|r| r["status"] == "PASS" || r["status"] == "FAIL");
            let group_pass =
                crate::policy::group_pass(severity, threshold, detected, selected.len(), complete);
            pass &= group_pass;
            groups.push(json!({"severity":severity,"killed":detected,"total":selected.len(),"pass":group_pass,"score":if selected.is_empty(){Value::Null}else{json!(100.0*detected as f64/selected.len() as f64)}}));
        }
        report["policy"]["groups"] = json!(groups);
        report["exit_code"] = json!(if incomplete > 0 {
            3
        } else if pass {
            0
        } else {
            1
        });
        report["verdict"] = json!(if incomplete > 0 {
            "INCOMPLETE"
        } else if pass {
            "PASS"
        } else {
            "FAIL"
        });
    }
    if mismatch && !early {
        report["exit_code"] = json!(4);
        report["verdict"] = json!("RULE_MISMATCH");
    }
    let after = workspace::snapshot_excluding(&v.root, Some(excluded))?;
    report["inputs"]["snapshot_after"] = json!(after);
    if before != after {
        report["exit_code"] = json!(3);
        report["verdict"] = json!("INCOMPLETE");
        report["errors"] = json!([{"code":"SNAPSHOT_CHANGED","affected_id":null,"message":"Input changed during execution","recovery":"Repeat on a stable snapshot"}]);
    }
    if early {
        report["errors"] = json!([{"code":"BASELINE_INCOMPLETE","affected_id":null,"message":"Build, baseline, or original witness evidence is incomplete or unstable","recovery":"Repair the project and repeat the evaluation"}]);
    }
    if mismatch && !early {
        report["errors"] = json!([{"code":"ORIGINAL_RULE_VIOLATION","affected_id":null,"message":"Original implementation violates an approved witness","recovery":"Review the implementation and approved rule"}]);
    }
    if incomplete > 0 {
        report["errors"] = json!([{"code":"MUTANT_EVIDENCE_INCOMPLETE","affected_id":null,"message":"At least one rule link lacks reproducible complete evidence","recovery":"Inspect witness and runner evidence"}]);
    }
    report["policy"]["incomplete_links"] = json!(incomplete);
    if !early && !mismatch && incomplete == 0 && killed + survived > 0 {
        report["score"] = json!(100.0 * killed as f64 / (killed + survived) as f64);
    }
    report["policy"]["decision_reason"] = json!(match report["exit_code"].as_i64() {
        Some(0) => "All severity thresholds pass with complete evidence",
        Some(1) => "A severity threshold or critical survivor fails policy",
        Some(4) => "The original violates an approved rule",
        _ => "Incomplete evidence cannot pass policy",
    });
    rules.sort_by_key(|r| r["id"].as_str().unwrap().to_string());
    report["rules"] = json!(rules);
    report["mutants"] = json!(mutants);
    report["runs"] = json!(runs);
    fs::create_dir_all(out.parent().ok_or_else(|| io("Missing output parent"))?).map_err(io)?;
    fs::create_dir(out).map_err(io)?;
    fs::create_dir(out.join("logs")).map_err(io)?;
    for (index, run) in report["runs"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .enumerate()
    {
        run["id"] = json!(index);
        for stream in ["stdout", "stderr"] {
            let name = format!("logs/{}-{}.txt", index, stream);
            let content = run["process"][stream]
                .as_str()
                .unwrap_or("")
                .replace(&root.to_string_lossy().to_string(), "<workspace>")
                .replace(&v.root.to_string_lossy().to_string(), "<project>");
            fs::write(
                out.join(&name),
                crate::evidence::bounded_tail(&crate::evidence::sanitize(&content)),
            )
            .map_err(io)?;
            run["process"].as_object_mut().unwrap().remove(stream);
            run[format!("{}_path", stream)] = json!(name);
        }
    }
    fs::create_dir(out.join("diffs")).map_err(io)?;
    for mutant in report["mutants"].as_array_mut().unwrap() {
        let id = mutant["id"].as_str().unwrap().to_string();
        let change = v.changes.iter().find(|c| c.id == id).unwrap();
        let rule = p.rules.iter().find(|r| r.id == change.rule_id).unwrap();
        mutant["operator"] = json!(rule.operator);
        let name = format!("diffs/{}.diff", id);
        let mut diff = format!(
            "--- a/{}\n+++ b/{}\n@@ -1,{} +1,{} @@\n",
            p.module,
            p.module,
            v.source.lines().count(),
            change.source.lines().count()
        );
        for line in v.source.lines() {
            diff.push_str(&format!("-{}\n", line));
        }
        for line in change.source.lines() {
            diff.push_str(&format!("+{}\n", line));
        }
        fs::write(out.join(&name), diff).map_err(io)?;
        mutant["diff_path"] = json!(name);
    }
    crate::evidence::sanitize_value(&mut report);
    crate::evidence::write_json(&out.join("report.json"), &report)?;
    Ok(report)
}
pub fn improve(path: &Path, out: &Path) -> Result<Value, EngineError> {
    let resolved_out = absolute_output(out)?;
    let out = resolved_out.as_path();
    if out.exists() {
        return Err(EngineError::new(
            "OUTPUT_EXISTS",
            "Output directory already exists",
            2,
        ));
    }
    let v = load_with_error_report(path, out, "improve")?;
    let snapshot = workspace::snapshot_excluding(&v.root, Some(out))?;
    fs::create_dir_all(out.parent().ok_or_else(|| io("Missing output parent"))?).map_err(io)?;
    fs::create_dir(out).map_err(io)?;
    let before = run_excluding(path, &out.join("before"), out)?;
    if before["exit_code"] != 1 {
        let mut result = before;
        prefix_artifacts(&mut result, "before");
        result["mode"] = json!("improve");
        result["patch_reason"] = json!("No confirmed survivors eligible for improvement");
        crate::evidence::write_json(&out.join("report.json"), &result)?;
        return Ok(result);
    }
    let temp = workspace::isolated_excluding(&v.root, Some(out))?;
    let root = temp.path();
    let mut selected: Vec<_> = v
        .plan
        .rules
        .iter()
        .filter(|r| {
            before["rules"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["id"] == r.id && s["status"] == "FAIL")
        })
        .collect();
    selected.sort_by_key(|r| {
        (
            match r.severity.as_str() {
                "critical" => 0,
                "high" => 1,
                _ => 2,
            },
            &r.id,
        )
    });
    let mut seen = BTreeSet::new();
    selected.retain(|r| seen.insert(format!("{:?}:{}", r.args, r.expected)));
    let java = v.plan.language == "java";
    let filename = if java {
        "src/test/java/RulemutGeneratedTest.java".to_string()
    } else {
        format!(
            "{}/rulemut.generated.test.ts",
            Path::new(&v.plan.module).parent().unwrap().display()
        )
    };
    if root.join(&filename).exists() {
        let mut result = before;
        prefix_artifacts(&mut result, "before");
        result["mode"] = json!("improve");
        result["patch_reason"] = json!("Generated test file already exists");
        crate::evidence::write_json(&out.join("report.json"), &result)?;
        return Ok(result);
    }
    let mut code = if java {
        "import org.junit.jupiter.api.Test;\nimport static org.junit.jupiter.api.Assertions.*;\npublic class RulemutGeneratedTest {\n".to_string()
    } else {
        format!(
            "import {{ test, expect }} from 'vitest';\nimport {{ {} as target }} from './{}';\n",
            v.plan.function,
            Path::new(&v.plan.module)
                .file_stem()
                .unwrap()
                .to_string_lossy()
        )
    };
    let plan_name = path
        .file_name()
        .ok_or_else(|| io("Missing plan filename"))?;
    let kills = |report: &Value| -> BTreeSet<String> {
        report["mutants"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| m["verdict"] == "KILLED")
            .map(|m| m["id"].as_str().unwrap().to_string())
            .collect()
    };
    let ids = |report: &Value| -> BTreeSet<String> {
        report["baseline"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|b| b["tests"].as_object())
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default()
    };
    let original_ids = ids(&before);
    let mut retained = before.clone();
    fs::create_dir_all(root.join(&filename).parent().unwrap()).map_err(io)?;
    for (index, rule) in selected.into_iter().enumerate() {
        if retained["rules"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == rule.id && r["status"] == "PASS")
        {
            continue;
        }
        if original_ids
            .iter()
            .any(|id| id.contains(&rule.id) || id.contains(&rule.id.replace('-', "_")))
        {
            continue;
        }
        let previous_code = code.clone();
        let args = rule
            .args
            .iter()
            .map(|a| a.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let id = rule.id.replace('-', "_");
        if java {
            let call = format!("{}({})", v.plan.function, args);
            let body = if rule.expected == "limit" {
                format!("assertEquals(\"limit\", assertThrows(IllegalArgumentException.class, () -> {}).getMessage());",call)
            } else {
                format!("assertEquals({}, {});", rule.expected, call)
            };
            code.push_str(&format!(" @Test void {}() {{ {} }}\n", id, body));
        } else {
            let call = format!("target({})", args);
            let body = if rule.expected == "limit" {
                format!(
                    "let caught: unknown; try {{ {}; }} catch(e) {{ caught=e; }} expect(caught).toBeInstanceOf(RangeError); expect((caught as Error).message).toBe('limit');",
                    call
                )
            } else {
                format!("const value = {}; expect(typeof value).toBe('number'); expect(value).toBe({});",call,rule.expected)
            };
            code.push_str(&format!("test('{}', () => {{ {} }});\n", rule.id, body));
        }
        let candidate = if java {
            format!("{}}}\n", code)
        } else {
            code.clone()
        };
        fs::write(root.join(&filename), candidate).map_err(io)?;
        let candidate_report = run(
            &root.join(plan_name),
            &out.join(format!("candidate-{}", index)),
        )?;
        let previous_kills = kills(&retained);
        let candidate_kills = kills(&candidate_report);
        let accepted = matches!(candidate_report["exit_code"].as_i64(), Some(0 | 1))
            && previous_kills.is_subset(&candidate_kills)
            && candidate_kills.len() > previous_kills.len()
            && original_ids.is_subset(&ids(&candidate_report));
        if accepted {
            retained = candidate_report;
        } else {
            code = previous_code;
        }
    }
    if java {
        code.push_str("}\n")
    };
    fs::create_dir_all(root.join(&filename).parent().unwrap()).map_err(io)?;
    fs::write(root.join(&filename), &code).map_err(io)?;
    let mut after = run(&root.join(plan_name), &out.join("after"))?;
    let old_kills: BTreeSet<_> = before["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["verdict"] == "KILLED")
        .map(|m| m["id"].as_str().unwrap())
        .collect();
    let new_kills: BTreeSet<_> = after["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["verdict"] == "KILLED")
        .map(|m| m["id"].as_str().unwrap())
        .collect();
    let stable = snapshot == workspace::snapshot_excluding(&v.root, Some(out))?;
    let accepted = stable
        && after["exit_code"] == 0
        && old_kills.is_subset(&new_kills)
        && new_kills.len() > old_kills.len()
        && original_ids.is_subset(&ids(&after));
    if accepted {
        let mut patch = format!(
            "--- /dev/null\n+++ b/{}\n@@ -0,0 +1,{} @@\n",
            filename,
            code.lines().count()
        );
        for line in code.lines() {
            patch.push('+');
            patch.push_str(line);
            patch.push('\n');
        }
        fs::write(out.join("tests.patch"), patch).map_err(io)?;
        after["patch"] = json!("tests.patch");
    } else {
        after["patch_reason"] = json!("Candidate did not produce a verified policy improvement");
        if !stable {
            after["exit_code"] = json!(3);
            after["verdict"] = json!("INCOMPLETE")
        }
    }
    prefix_artifacts(&mut after, "after");
    after["mode"] = json!("improve");
    crate::evidence::write_json(&out.join("report.json"), &after)?;
    Ok(after)
}

// Rebase copied evidence references without changing nested reports.
fn prefix_artifacts(report: &mut Value, prefix: &str) {
    for run in report["runs"].as_array_mut().into_iter().flatten() {
        for key in ["stdout_path", "stderr_path"] {
            if let Some(path) = run[key].as_str() {
                run[key] = json!(format!("{prefix}/{path}"));
            }
        }
    }
    for mutant in report["mutants"].as_array_mut().into_iter().flatten() {
        if let Some(path) = mutant["diff_path"].as_str() {
            mutant["diff_path"] = json!(format!("{prefix}/{path}"));
        }
    }
}
