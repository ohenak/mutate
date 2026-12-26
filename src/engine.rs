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

fn float_equals_i64(f: f64, i: i64) -> bool {
    f.is_finite()
        && f.fract() == 0.0
        && f >= (i64::MIN as f64)
        && f < 9223372036854775808.0_f64
        && (f as i64) == i
}

fn float_equals_u64(f: f64, u: u64) -> bool {
    f.is_finite()
        && f.fract() == 0.0
        && f >= 0.0
        && f < 18446744073709551616.0_f64
        && (f as u64) == u
}

pub(crate) fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(na), Value::Number(nb)) => {
            if let (Some(ia), Some(ib)) = (na.as_i64(), nb.as_i64()) {
                ia == ib
            } else if let (Some(ua), Some(ub)) = (na.as_u64(), nb.as_u64()) {
                ua == ub
            } else if let (Some(ia), Some(ub)) = (na.as_i64(), nb.as_u64()) {
                i128::from(ia) == i128::from(ub)
            } else if let (Some(ua), Some(ib)) = (na.as_u64(), nb.as_i64()) {
                i128::from(ua) == i128::from(ib)
            } else if let (Some(ia), Some(fb)) = (na.as_i64(), nb.as_f64()) {
                float_equals_i64(fb, ia)
            } else if let (Some(fa), Some(ib)) = (na.as_f64(), nb.as_i64()) {
                float_equals_i64(fa, ib)
            } else if let (Some(ua), Some(fb)) = (na.as_u64(), nb.as_f64()) {
                float_equals_u64(fb, ua)
            } else if let (Some(fa), Some(ub)) = (na.as_f64(), nb.as_u64()) {
                float_equals_u64(fa, ub)
            } else {
                match (na.as_f64(), nb.as_f64()) {
                    (Some(fa), Some(fb)) => fa == fb,
                    _ => false,
                }
            }
        }
        (Value::Array(aa), Value::Array(ab)) => {
            aa.len() == ab.len() && aa.iter().zip(ab).all(|(x, y)| values_equal(x, y))
        }
        (Value::Object(oa), Value::Object(ob)) => {
            oa.len() == ob.len()
                && oa
                    .iter()
                    .all(|(k, va)| ob.get(k).is_some_and(|vb| values_equal(va, vb)))
        }
        _ => a == b,
    }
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
            let (a, ra) = adapters::witness_typed(root, p, rule, &v.param_types, v.return_type)?;
            let (b, rb) = adapters::witness_typed(root, p, rule, &v.param_types, v.return_type)?;
            for process in ra.into_iter().chain(rb) {
                runs.push(json!({"stage":"original-witness","rule":rule.id,"process":process}));
            }
            if a.is_null() || !values_equal(&a, &b) {
                early = true
            } else if !values_equal(&a, &rule.expected) {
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
                    let (a, ra) =
                        adapters::witness_typed(root, p, rule, &v.param_types, v.return_type)?;
                    let (b, rb) =
                        adapters::witness_typed(root, p, rule, &v.param_types, v.return_type)?;
                    good =
                        !a.is_null() && values_equal(&a, &b) && !values_equal(&a, &rule.expected);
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
        match Path::new(&v.plan.module).parent() {
            Some(parent) if !parent.as_os_str().is_empty() => {
                format!("{}/rulemut.generated.test.ts", parent.display())
            }
            _ => "rulemut.generated.test.ts".to_string(),
        }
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
    let _ = adapters::check(root, &v.plan)?;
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
        code.push_str(&render_generated_test(
            rule,
            &v.plan.function,
            &v.param_types,
            v.return_type,
            java,
        )?);
        for extra in boundary_followup_rules(root, &v, rule)? {
            code.push_str(&render_generated_test(
                &extra,
                &v.plan.function,
                &v.param_types,
                v.return_type,
                java,
            )?);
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

fn parse_boundary_limit(rule: &plan::Rule) -> Option<i64> {
    for text in [&rule.before, &rule.after] {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'0'
                && i + 1 < bytes.len()
                && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
            {
                let start = i + 2;
                let mut end = start;
                while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                    end += 1;
                }
                if end > start {
                    if let Ok(v) = i64::from_str_radix(&text[start..end], 16) {
                        return Some(v);
                    }
                }
                i = end;
                continue;
            }
            if bytes[i].is_ascii_digit()
                || (bytes[i] == b'-' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())
            {
                let start = i;
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if let Ok(v) = text[start..i].parse::<i64>() {
                    return Some(v);
                }
                continue;
            }
            i += 1;
        }
    }
    None
}

fn length_limit(rule: &plan::Rule) -> Option<usize> {
    if !(rule.before.contains("length") || rule.after.contains("length")) {
        return None;
    }
    if let Some(n) = parse_boundary_limit(rule) {
        return usize::try_from(n).ok();
    }
    rule.args
        .iter()
        .find_map(|a| a.as_str().map(|s| s.chars().count()))
}

fn with_string_length(args: &[Value], len: usize) -> Option<Vec<Value>> {
    let mut next = args.to_vec();
    let idx = next.iter().position(|a| a.is_string())?;
    let seed = next[idx].as_str().unwrap_or("a");
    let fill = seed.chars().next().unwrap_or('a');
    next[idx] = json!(fill.to_string().repeat(len));
    Some(next)
}

fn with_numeric_value(args: &[Value], value: i64) -> Option<Vec<Value>> {
    let mut next = args.to_vec();
    let idx = next
        .iter()
        .position(|a| a.as_i64().is_some() || a.as_f64().is_some())?;
    next[idx] = json!(value);
    Some(next)
}

fn past_limit_value(rule: &plan::Rule, limit: i64) -> i64 {
    if rule.before.contains('<') || rule.after.contains('<') {
        limit.saturating_sub(1)
    } else {
        limit.saturating_add(1)
    }
}

fn boundary_followup_rules(
    root: &Path,
    v: &plan::Validated,
    rule: &plan::Rule,
) -> Result<Vec<plan::Rule>, EngineError> {
    if rule.operator != "boundary" {
        return Ok(vec![]);
    }
    let mut wanted = vec![];
    if let Some(limit) = length_limit(rule) {
        if let Some(at) = with_string_length(&rule.args, limit) {
            wanted.push((format!("{}-AT", rule.id), at));
        }
        if let Some(past) = with_string_length(&rule.args, limit.saturating_add(1)) {
            wanted.push((format!("{}-PAST", rule.id), past));
        }
    } else if let Some(limit) = parse_boundary_limit(rule) {
        wanted.push((
            format!("{}-AT", rule.id),
            with_numeric_value(&rule.args, limit).unwrap_or_else(|| rule.args.clone()),
        ));
        let past = past_limit_value(rule, limit);
        wanted.push((
            format!("{}-PAST", rule.id),
            with_numeric_value(&rule.args, past).unwrap_or_else(|| rule.args.clone()),
        ));
    }
    let mut extras = vec![];
    let mut seen = BTreeSet::new();
    seen.insert(format!("{:?}", rule.args));
    for (id, args) in wanted {
        if !seen.insert(format!("{:?}", args)) {
            continue;
        }
        let mut probe = rule.clone();
        probe.id = id;
        probe.args = args;
        let (observed, _) =
            adapters::witness_typed(root, &v.plan, &probe, &v.param_types, v.return_type)?;
        if observed.is_null() {
            continue;
        }
        probe.expected = observed;
        extras.push(probe);
    }
    Ok(extras)
}

pub(crate) fn render_generated_test(
    rule: &plan::Rule,
    function: &str,
    param_types: &[plan::ValueType],
    return_type: plan::ValueType,
    java: bool,
) -> Result<String, EngineError> {
    let args = adapters::render_typed_args(&rule.args, param_types, java)
        .ok_or_else(|| io("Cannot render rule arguments"))?;
    let exc_expected = plan::parse_exception_expected(&rule.expected, java);
    if java {
        let id = rule.id.replace('-', "_");
        let call = format!("{function}({args})");
        let body = if rule.expected == "limit" {
            format!("assertEquals(\"limit\", assertThrows(IllegalArgumentException.class, () -> {call}).getMessage());")
        } else if let Some((exc_type, exc_msg)) = exc_expected {
            let msg = adapters::escape_string_literal(exc_msg, true);
            format!(
                "assertEquals({msg}, assertThrows({exc_type}.class, () -> {call}).getMessage());"
            )
        } else {
            let expected = adapters::render_typed_literal(&rule.expected, return_type, true)
                .ok_or_else(|| io("Cannot render expected value"))?;
            format!("assertEquals({expected}, {call});")
        };
        Ok(format!(" @Test void {id}() {{ {body} }}\n"))
    } else {
        let call = format!("target({args})");
        let body = if rule.expected == "limit" {
            format!(
                "let caught: unknown; try {{ {call}; }} catch(e) {{ caught=e; }} expect(caught).toBeInstanceOf(RangeError); expect((caught as Error).message).toBe('limit');"
            )
        } else if let Some((exc_type, exc_msg)) = exc_expected {
            let ty = adapters::escape_string_literal(exc_type, false);
            let msg = adapters::escape_string_literal(exc_msg, false);
            format!(
                "let caught: unknown; try {{ {call}; }} catch(e) {{ caught=e; }} expect(caught).toBeTruthy(); expect((caught as {{ constructor?: {{ name?: string }}; name?: string }})?.constructor?.name ?? (caught as Error)?.name).toBe({ty}); expect((caught as Error)?.message).toBe({msg});"
            )
        } else {
            let ts_typeof = match return_type {
                plan::ValueType::Number => "number",
                plan::ValueType::Boolean => "boolean",
                plan::ValueType::String => "string",
                _ => return Err(io("Unsupported TypeScript return type")),
            };
            let expected = adapters::render_typed_literal(&rule.expected, return_type, false)
                .ok_or_else(|| io("Cannot render expected value"))?;
            format!("const value = {call}; expect(typeof value).toBe('{ts_typeof}'); expect(value).toBe({expected});")
        };
        Ok(format!("test('{}', () => {{ {body} }});\n", rule.id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Rule, ValueType};

    #[test]
    fn numeric_equality_handles_int_float_and_large_i64_precision() {
        assert!(values_equal(&json!(10), &json!(10.0)));
        assert!(values_equal(&json!(10.0), &json!(10)));
        assert!(values_equal(&json!(0), &json!(-0.0)));
        assert!(!values_equal(&json!(10), &json!(10.5)));
        assert!(!values_equal(
            &json!(9007199254740992i64),
            &json!(9007199254740993i64)
        ));
        assert!(!values_equal(
            &json!(9007199254740992.0),
            &json!(9007199254740993i64)
        ));
        assert!(values_equal(
            &json!({"exception": "IllegalStateException", "message": "bad"}),
            &json!({"exception": "IllegalStateException", "message": "bad"})
        ));
    }

    #[test]
    fn generates_typed_and_exception_tests_for_java_and_typescript() {
        let java_rule = Rule {
            id: "J-01".into(),
            severity: "critical".into(),
            before: "a < b".into(),
            after: "a <= b".into(),
            args: vec![json!(5000000000i64), json!(10), json!(true), json!("hi")],
            expected: json!(10),
            approved: true,
            operator: "boundary".into(),
        };
        let java_test = render_generated_test(
            &java_rule,
            "shop.App.eval",
            &[
                ValueType::Long,
                ValueType::Double,
                ValueType::Boolean,
                ValueType::String,
            ],
            ValueType::Double,
            true,
        )
        .unwrap();
        assert!(
            java_test.contains("assertEquals(10.0, shop.App.eval(5000000000L,10.0,true,\"hi\"));")
        );

        let ts_exc = Rule {
            id: "T-02".into(),
            severity: "critical".into(),
            before: "a < 0".into(),
            after: "a <= 0".into(),
            args: vec![json!(-1), json!("ok")],
            expected: json!({"exception": "CustomError", "message": "bad 'msg'"}),
            approved: true,
            operator: "boundary".into(),
        };
        let ts_test = render_generated_test(
            &ts_exc,
            "eval",
            &[ValueType::Number, ValueType::String],
            ValueType::String,
            false,
        )
        .unwrap();
        assert!(ts_test.contains("toBe(\"CustomError\")"));
        assert!(ts_test.contains("toBe(\"bad 'msg'\")"));
    }
}
