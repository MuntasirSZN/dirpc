use dirpc::process::detectable::{match_process, path_filename, path_variants, strip_64_suffix};
use dirpc::sample_entries;
use smallvec::smallvec;

fn temp_redb_path(label: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "dirpc_test_{}_{}_{}.redb",
        std::process::id(),
        // Add a monotonic counter so that helper calls within the same process
        // with the same label still get distinct paths.
        {
            use dirpc::Atomic;
            use std::sync::atomic::Ordering;
            static COUNTER: Atomic = Atomic::new(0);
            COUNTER.fetch_add(1, Ordering::Relaxed)
        },
        label,
    ))
}

fn sibling_with_extension(redb_path: &std::path::Path, ext: &str) -> std::path::PathBuf {
    match redb_path.extension() {
        Some(_) => redb_path.with_extension(ext),
        None => {
            let mut s = redb_path.as_os_str().to_os_string();
            s.push(format!(".{ext}"));
            std::path::PathBuf::from(s)
        }
    }
}

#[test]
fn test_path_variants_simple() {
    let vs = path_variants("/usr/bin/csgo");
    assert!(vs.iter().any(|v| v == "csgo"));
    assert!(vs.iter().any(|v| v == "bin/csgo"));
    assert!(vs.iter().any(|v| v == "usr/bin/csgo"));
}

#[test]
fn test_path_variants_max_four_components() {
    let vs = path_variants("/a/b/c/d/e/game");
    // Only last 4 components.
    assert!(vs.iter().any(|v| v == "game"));
    assert!(vs.iter().any(|v| v == "e/game"));
    assert!(vs.iter().any(|v| v == "d/e/game"));
    assert!(vs.iter().any(|v| v == "c/d/e/game"));
    // 5-component variant should NOT appear.
    assert!(!vs.iter().any(|v| v == "b/c/d/e/game"));
}

#[test]
fn test_strip_64_suffix() {
    assert_eq!(strip_64_suffix("game64"), "game");
    assert_eq!(strip_64_suffix("gamex64"), "game");
    assert_eq!(strip_64_suffix("game_64"), "game");
    assert_eq!(strip_64_suffix("game.x64"), "game");
    assert_eq!(strip_64_suffix("game"), "game");
    // Must NOT strip "64" from the middle of a name.
    assert_eq!(strip_64_suffix("base64encoder"), "base64encoder");
}

#[test]
fn test_path_filename() {
    assert_eq!(path_filename("/usr/bin/csgo"), "csgo");
    assert_eq!(path_filename(r"C:\games\overwatch.exe"), "overwatch.exe");
    assert_eq!(path_filename("csgo"), "csgo");
    assert_eq!(path_filename("/usr/bin/csgo///"), "csgo");
    assert_eq!(path_filename(r"C:\games\overwatch.exe\\"), "overwatch.exe");
    // All-separator paths return empty string.
    assert_eq!(path_filename("///"), "");
    assert_eq!(path_filename(""), "");
}

#[test]
fn test_path_variants_includes_64_cleaned() {
    let vs = path_variants("/opt/csgo64");
    assert!(vs.iter().any(|v| v == "csgo64"));
    assert!(vs.iter().any(|v| v == "csgo")); // stripped variant
}

#[test]
fn test_match_process_found_by_filename() {
    let entries = sample_entries();
    let entry = match_process("/home/user/.steam/csgo", &[], &entries);
    assert!(entry.is_some());
    assert_eq!(entry.unwrap().id, "359550717720469504");
}

#[test]
fn test_match_process_found_win_exe() {
    let entries = sample_entries();
    let entry = match_process(r"C:\games\overwatch.exe", &[], &entries);
    assert!(entry.is_some());
    assert_eq!(entry.unwrap().name, "Overwatch");
}

#[test]
fn test_match_process_cs2() {
    let entries = sample_entries();
    let entry = match_process("/home/user/.steam/cs2", &[], &entries);
    assert!(entry.is_some());
    assert_eq!(entry.unwrap().id, "1073232715901124688");
}

#[test]
fn test_match_process_no_match() {
    let entries = sample_entries();
    let entry = match_process("/usr/bin/notepad", &[], &entries);
    assert!(entry.is_none());
}

#[test]
fn test_match_process_exact_name_prefix() {
    // Build a synthetic entry that uses '>' prefix to require exact filename match.
    use dirpc::process::detectable::{DetectableEntry, Executable};

    let entries = vec![DetectableEntry {
        id: "test".into(),
        name: "TestGame".into(),
        executables: smallvec![Executable {
            name: ">testgame".into(),
            is_launcher: false,
            arguments: None,
            os: None,
        }],
    }];

    // Any path whose last component is "testgame" should match.
    assert!(match_process("/opt/testgame", &[], &entries).is_some());
    assert!(match_process("/opt/other/testgame", &[], &entries).is_some());
    // A different filename must not match.
    assert!(match_process("/opt/othertestgame", &[], &entries).is_none());
    assert!(match_process("/opt/testgame2", &[], &entries).is_none());
}

#[test]
fn test_match_process_with_required_args() {
    use dirpc::process::detectable::{DetectableEntry, Executable};

    let entries = vec![DetectableEntry {
        id: "argtest".into(),
        name: "ArgGame".into(),
        executables: smallvec![Executable {
            name: "launcher".into(),
            is_launcher: true,
            arguments: Some(smallvec!["--game=mygame".into()]),
            os: None,
        }],
    }];

    // Without required arg → no match.
    assert!(match_process("/usr/bin/launcher", &[], &entries).is_none());
    // With required arg → match.
    assert!(match_process("/usr/bin/launcher", &["--game=mygame"], &entries).is_some());
}

#[test]
fn test_detectable_json_loads() {
    let entries = sample_entries();
    assert!(!entries.is_empty());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_empty_rebuild_is_empty() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("empty");
    let db = DetectableDb::rebuild(&path, &[]).await.unwrap();
    assert!(db.is_empty());
    assert_eq!(db.fst_len(), 0);
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_rebuild_has_correct_fst_len() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("fst_len");
    let entries = sample_entries();
    let db = DetectableDb::rebuild(&path, &entries).await.unwrap();
    assert!(!db.is_empty());
    // sample_entries() has 3 unique executable names: csgo, overwatch.exe, cs2
    assert_eq!(db.fst_len(), 3);
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_match_process_hit() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("hit");
    let db = DetectableDb::rebuild(&path, &sample_entries())
        .await
        .unwrap();
    let result = db.match_process("/home/user/.steam/csgo", &[]);
    assert!(result.is_some());
    let (id, name) = result.unwrap();
    assert_eq!(id, "359550717720469504");
    assert_eq!(name, "Counter-Strike: Global Offensive");
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_match_process_miss() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("miss");
    let db = DetectableDb::rebuild(&path, &sample_entries())
        .await
        .unwrap();
    assert!(db.match_process("/usr/bin/notepad", &[]).is_none());
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_match_windows_path() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("win");
    let db = DetectableDb::rebuild(&path, &sample_entries())
        .await
        .unwrap();
    let result = db.match_process(r"C:\games\overwatch.exe", &[]);
    assert!(result.is_some());
    let (_, name) = result.unwrap();
    assert_eq!(name, "Overwatch");
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_match_cs2() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("cs2");
    let db = DetectableDb::rebuild(&path, &sample_entries())
        .await
        .unwrap();
    let result = db.match_process("/home/user/.steam/cs2", &[]);
    assert!(result.is_some());
    let (id, _) = result.unwrap();
    assert_eq!(id, "1073232715901124688");
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_open_existing() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("open");
    // Build and immediately drop (closes the file handles).
    {
        DetectableDb::rebuild(&path, &sample_entries())
            .await
            .unwrap();
    }
    // Re-open the existing file – FST must be reconstructed and matches must work.
    let db = DetectableDb::open(&path).unwrap();
    assert!(!db.is_empty());
    assert_eq!(db.fst_len(), 3);
    assert!(db.match_process("/home/user/.steam/csgo", &[]).is_some());
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_match_exact_filename_prefix() {
    use dirpc::process::detectable::{DetectableDb, DetectableEntry, Executable};
    let path = temp_redb_path("exact");
    let entries = vec![DetectableEntry {
        id: "exact_id".into(),
        name: "ExactGame".into(),
        executables: smallvec![Executable {
            name: ">exactgame".into(),
            is_launcher: false,
            arguments: None,
            os: None,
        }],
    }];
    let db = DetectableDb::rebuild(&path, &entries).await.unwrap();
    // Any path whose final component is "exactgame" should match.
    assert!(db.match_process("/opt/exactgame", &[]).is_some());
    assert!(db.match_process("/opt/other/exactgame", &[]).is_some());
    // A different filename must not match.
    assert!(db.match_process("/opt/notexactgame", &[]).is_none());
    assert!(db.match_process("/opt/exactgame2", &[]).is_none());
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_match_required_args() {
    use dirpc::process::detectable::{DetectableDb, DetectableEntry, Executable};
    let path = temp_redb_path("args");
    let entries = vec![DetectableEntry {
        id: "arg_id".into(),
        name: "ArgGame".into(),
        executables: smallvec![Executable {
            name: "launcher".into(),
            is_launcher: true,
            arguments: Some(smallvec!["--game=mygame".into()]),
            os: None,
        }],
    }];
    let db = DetectableDb::rebuild(&path, &entries).await.unwrap();
    // Without required arg → no match.
    assert!(db.match_process("/usr/bin/launcher", &[]).is_none());
    // With required arg → match.
    assert!(
        db.match_process("/usr/bin/launcher", &["--game=mygame"])
            .is_some()
    );
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_rebuild_is_idempotent() {
    use dirpc::process::detectable::DetectableDb;
    let path = temp_redb_path("idempotent");
    // First build.
    let db1 = DetectableDb::rebuild(&path, &sample_entries())
        .await
        .unwrap();
    let len1 = db1.fst_len();
    drop(db1);
    // Rebuild with the same entries – must overwrite the old file cleanly.
    let db2 = DetectableDb::rebuild(&path, &sample_entries())
        .await
        .unwrap();
    assert_eq!(db2.fst_len(), len1);
    assert!(db2.match_process("/home/user/.steam/csgo", &[]).is_some());
    let _ = std::fs::remove_file(&path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_writes_fst_file_and_reuses_it() {
    use dirpc::process::detectable::DetectableDb;

    // Use parameterised paths so this test never touches the production
    // cache directory.  Two parallel test runs each get a unique pair.
    let db_path = temp_redb_path("fst_file");
    let fst_path = sibling_with_extension(&db_path, "fst");

    // Rebuild must produce both the redb and the FST file at the supplied
    // path.
    let db = DetectableDb::rebuild_with_fst(&db_path, &fst_path, &sample_entries())
        .await
        .unwrap();
    assert_eq!(db.fst_len(), 3);
    let meta =
        std::fs::metadata(&fst_path).expect("FST file was not created at the supplied fst_path");
    // FST header alone is ≥ 36 bytes; with 3 short keys it must be larger.
    assert!(
        meta.len() > 50,
        "FST file is suspiciously small: {} bytes",
        meta.len()
    );

    // Drop the DB and re-open with the same paths: the FST must now be
    // loaded from the mmap'd file, not rebuilt in memory.  After `drop`
    // the old mmap is unmapped, but the on-disk FST persists.
    drop(db);
    let db2 = DetectableDb::open_with_fst(&db_path, &fst_path).unwrap();
    assert_eq!(db2.fst_len(), 3);
    assert!(db2.match_process("/home/user/.steam/csgo", &[]).is_some());
    // Opening must not have truncated the FST file.
    let meta2 = std::fs::metadata(&fst_path).unwrap();
    assert!(meta2.len() > 0, "FST file disappeared after open");

    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(&fst_path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_open_rebuilds_stale_fst_atomically() {
    use dirpc::process::detectable::DetectableDb;

    let db_path = temp_redb_path("stale_fst");
    let fst_path = sibling_with_extension(&db_path, "fst");

    // First build, then drop the DB so the FST file is fully written.
    {
        let _ = DetectableDb::rebuild_with_fst(&db_path, &fst_path, &sample_entries())
            .await
            .unwrap();
    }
    // Truncate the FST file to simulate a partial / crashed previous write.
    // The on-disk redb is still authoritative; `open` must detect the
    // mismatch and rebuild the FST from EXES.
    std::fs::write(&fst_path, b"corrupt FST bytes").unwrap();

    let db = DetectableDb::open_with_fst(&db_path, &fst_path).unwrap();
    assert_eq!(db.fst_len(), 3);
    assert!(db.match_process("/home/user/.steam/csgo", &[]).is_some());

    // The recovered FST file is now a real FST and must be larger than the
    // 18-byte stub we wrote.
    let len = std::fs::metadata(&fst_path).unwrap().len();
    assert!(len > 50, "FST was not rebuilt: only {len} bytes on disk");

    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(&fst_path);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_open_with_missing_fst_succeeds() {
    use dirpc::process::detectable::DetectableDb;

    let db_path = temp_redb_path("missing_fst");
    let fst_path = sibling_with_extension(&db_path, "fst");
    let _ = std::fs::remove_file(&fst_path);

    // First build, then drop so the redb is on disk.
    {
        let _ = DetectableDb::rebuild_with_fst(&db_path, &fst_path, &sample_entries())
            .await
            .unwrap();
    }
    // Delete the FST to simulate a fresh open with no FST cache.
    let _ = std::fs::remove_file(&fst_path);

    let db = DetectableDb::open_with_fst(&db_path, &fst_path).unwrap();
    // EXES still has 3 entries, so the FST must be rebuilt and mmap'd.
    assert_eq!(db.fst_len(), 3);
    assert!(db.match_process("/home/user/.steam/csgo", &[]).is_some());

    let _ = std::fs::remove_file(&db_path);
    let _ = std::fs::remove_file(&fst_path);
}

/// Return `redb_path` with its file extension replaced by `ext`.  Falls
/// back to appending `.<ext>` if the path has no extension.

#[compio::test]
#[cfg(not(miri))]
async fn test_detectable_db_matches_entry_without_executables_by_dir() {
    use dirpc::process::detectable::DetectableDb;

    let path = temp_redb_path("empty_exec");
    let entries = vec![dirpc::process::detectable::DetectableEntry {
        id: "fh6".into(),
        name: "Forza Horizon 6".into(),
        executables: smallvec![],
    }];
    let db = DetectableDb::rebuild(&path, &entries).await.unwrap();
    let result = db.match_process("/games/Forza Horizon 6", &[]);
    assert!(result.is_some());
    let (id, name) = result.unwrap();
    assert_eq!(id, "fh6");
    assert_eq!(name, "Forza Horizon 6");
    let _ = std::fs::remove_file(&path);
}
