use std::process::Command;

#[test]
fn default_is_offline_and_reports_counts_without_app_names_or_ids() {
    let result = Command::new(env!("CARGO_BIN_EXE_probe")).output().unwrap();
    assert!(result.status.success());
    let report = String::from_utf8(result.stdout).unwrap();
    assert!(report.contains("Synthetic"));
    assert!(report.contains("dock=2 pages=[3, 3]"));
    assert!(report.contains("bundle_entries=6 distinct=5 folders=1 folder_pages=2"));
    assert!(report.contains("widgets=2 stacks=1 web_clips=1 unknown=1"));
    assert!(report.contains("inventory=7 absent_from_layout=1 absent_from_inventory=0"));
    assert!(report.contains("small=1 medium=1 large=0 selection_ids=1"));
    assert!(report.contains("display_only_matches=1 placeholder_matches=1"));
    assert!(report.contains("hidden_tag=0 placeholder=1 category_field=1"));
    assert!(!report.contains("example.") && !report.contains("Travel"));
    assert!(result.stderr.is_empty());
}

#[test]
fn rejects_unknown_options() {
    let result = Command::new(env!("CARGO_BIN_EXE_probe"))
        .arg("--apply")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
}
