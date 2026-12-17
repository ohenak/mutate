use rulemut::workspace::{isolated, isolated_execution};
use std::fs;

#[test]
fn execution_copies_prepared_outputs_without_shared_writes() {
    let original = tempfile::tempdir().unwrap();
    fs::write(original.path().join("source.ts"), "original").unwrap();
    let prepared = isolated(original.path()).unwrap();
    for file in [
        "target/classes/A.class",
        "target/test-classes/T.class",
        "build/classes/A.class",
        "node_modules/pkg/index.js",
    ] {
        let path = prepared.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "prepared").unwrap();
    }
    let first = isolated_execution(prepared.path()).unwrap();
    for file in [
        "target/classes/A.class",
        "target/test-classes/T.class",
        "build/classes/A.class",
        "node_modules/pkg/index.js",
    ] {
        assert_eq!(
            fs::read_to_string(first.path().join(file)).unwrap(),
            "prepared"
        );
        fs::write(first.path().join(file), "changed").unwrap();
    }
    fs::write(first.path().join("source.ts"), "changed").unwrap();
    fs::write(first.path().join("state"), "changed").unwrap();
    let second = isolated_execution(prepared.path()).unwrap();
    assert!(!second.path().join("state").exists());
    assert_eq!(
        fs::read_to_string(second.path().join("source.ts")).unwrap(),
        "original"
    );
    assert_eq!(
        fs::read_to_string(original.path().join("source.ts")).unwrap(),
        "original"
    );
    for file in [
        "target/classes/A.class",
        "target/test-classes/T.class",
        "build/classes/A.class",
        "node_modules/pkg/index.js",
    ] {
        assert_eq!(
            fs::read_to_string(prepared.path().join(file)).unwrap(),
            "prepared"
        );
        assert_eq!(
            fs::read_to_string(second.path().join(file)).unwrap(),
            "prepared"
        );
    }
    assert!(!isolated(prepared.path())
        .unwrap()
        .path()
        .join("target")
        .exists());
}

#[test]
fn execution_materializes_internal_files_and_rejects_external_links() {
    use std::os::unix::fs::symlink;
    let base = tempfile::tempdir().unwrap();
    fs::write(base.path().join("file"), "base").unwrap();
    symlink(base.path().join("file"), base.path().join("link")).unwrap();
    let copy = isolated_execution(base.path()).unwrap();
    assert!(!fs::symlink_metadata(copy.path().join("link"))
        .unwrap()
        .file_type()
        .is_symlink());
    fs::write(copy.path().join("link"), "changed").unwrap();
    assert_eq!(
        fs::read_to_string(base.path().join("file")).unwrap(),
        "base"
    );
    let external = tempfile::tempdir().unwrap();
    fs::write(external.path().join("file"), "external").unwrap();
    symlink(external.path().join("file"), base.path().join("escape")).unwrap();
    assert!(isolated_execution(base.path()).is_err());
    fs::remove_file(base.path().join("escape")).unwrap();
    symlink(base.path(), base.path().join("cycle")).unwrap();
    assert!(isolated_execution(base.path()).is_err());
}
