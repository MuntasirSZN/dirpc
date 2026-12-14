pub mod detectable;

use ahash::{AHashMap, AHashSet};
use compact_str::CompactString;
use smallvec::SmallVec;
use std::sync::Arc;

use serde_json::json;
use tracing::{debug, info, warn};

use crate::server::ServerState;
use detectable::{
    DetectableDb, apply_overrides, cache_db_path, load_entries_with_overrides, load_overrides,
};

/// Information about a single running process.
#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    /// Path to the executable (`argv[0]`).
    pub path: CompactString,
    /// Additional command-line arguments (argv[1..]).
    pub args: SmallVec<[CompactString; 8]>,
}

/// Read the current process list using [`sysinfo`] (cross-platform).
pub async fn get_process_list() -> Vec<ProcessInfo> {
    use sysinfo::System;
    let Ok(sys) = System::new() else {
        return Vec::new();
    };
    get_process_list_with_system(sys)
        .await
        .map_or_else(Vec::new, |(_sys, processes)| processes)
}

async fn get_process_list_with_system(
    mut sys: sysinfo::System,
) -> Option<(sysinfo::System, Vec<ProcessInfo>)> {
    match compio::runtime::spawn_blocking(|| {
        use sysinfo::ProcessesToUpdate;
        // Prune vanished processes: with remove_dead=false sysinfo keeps
        // them (with stale status/cmdline), so exited games would linger
        // as detected forever and never emit their lost/clear event.
        sys.refresh_processes(ProcessesToUpdate::All, true);

        let processes = sys
            .processes()
            .values()
            .filter_map(|proc| {
                // Dead/zombie and stopped processes can linger with a stale
                // cmdline; treating them as running games causes phantom or
                // stuck activities.
                if matches!(
                    proc.status(),
                    sysinfo::ProcessStatus::Zombie
                        | sysinfo::ProcessStatus::Dead
                        | sysinfo::ProcessStatus::Stop
                        | sysinfo::ProcessStatus::Tracing
                        | sysinfo::ProcessStatus::Wakekill
                ) {
                    return None;
                }
                // `exe()` is empty for some processes (wrapped/short-lived
                // launchers, some Wine builds); fall back to argv[0] so games
                // started without an absolute path are still detected.
                let path = proc
                    .exe()
                    .map(|exe| exe.to_string_lossy().into_owned())
                    .filter(|exe| !exe.is_empty())
                    .or_else(|| {
                        proc.cmd()
                            .first()
                            .map(|arg0| arg0.to_string_lossy().into_owned())
                    })?;
                if path.is_empty() {
                    return None;
                }
                let args: SmallVec<[CompactString; 8]> = proc
                    .cmd()
                    .iter()
                    .skip(1) // skip argv[0] (the executable itself)
                    .map(|s| CompactString::from(s.to_string_lossy().as_ref()))
                    .collect();
                Some(ProcessInfo {
                    pid: proc.pid().as_u32(),
                    path: CompactString::from(path.as_str()),
                    args,
                })
            })
            .collect();
        (sys, processes)
    })
    .await
    {
        Ok(result) => Some(result),
        Err(_) => sysinfo::System::new().ok().map(|sys| (sys, Vec::new())),
    }
}

/// Run the process scanner loop: every 5 seconds scan running processes and
/// emit `SET_ACTIVITY` events for newly detected or lost games.
///
/// ## Startup
/// 1. Try to open an existing `redb` file; if it is populated, skip a network
///    round-trip entirely.  The on-disk `detectable.fst` is mmap'd and used
///    directly for the hot-path membership test.
/// 2. Otherwise fetch the Discord detectable list, write it into redb, and
///    build the FST file (atomically) before mmap-ing it.
///
/// ## Refresh
/// Once per week the list is re-fetched.  A 304 Not-Modified response leaves
/// the existing database untouched.
pub async fn start_process_scanner(state: Arc<ServerState>) {
    use sysinfo::System;

    let db_path = cache_db_path();
    let overrides = load_overrides();

    // ── Initial load ─────────────────────────────────────────────────────────
    // A user override file can add or replace detected apps. When it exists we
    // rebuild from the cached entries so overrides apply without a network trip.
    let cached = DetectableDb::open(&db_path).ok().filter(|d| !d.is_empty());
    let rebuilt = match cached {
        Some(d) if overrides.is_empty() => {
            info!(
                "Process scanner started (redb open, {} exe names in FST)",
                d.fst_len()
            );
            Some(d)
        }
        Some(d) => {
            let mut entries = d.entries().unwrap_or_default();
            apply_overrides(&mut entries, overrides.clone());
            match DetectableDb::rebuild(&db_path, &entries).await {
                Ok(rebuilt) => {
                    info!(
                        "Applied {} detection override(s), {} exe names in FST",
                        overrides.len(),
                        rebuilt.fst_len()
                    );
                    Some(rebuilt)
                }
                Err(e) => {
                    warn!("Failed to apply detection overrides: {e}");
                    Some(d)
                }
            }
        }
        None => None,
    };

    let mut db = match rebuilt {
        Some(db) => db,
        None => {
            info!("Building detectable database from Discord API…");
            let entries = load_entries_with_overrides().await;
            match DetectableDb::rebuild(&db_path, &entries).await {
                Ok(d) => {
                    info!(
                        "Process scanner started ({} entries, {} exe names in FST)",
                        entries.len(),
                        d.fst_len()
                    );
                    d
                }
                Err(e) => {
                    warn!("Failed to build detectable database: {e}; game detection disabled");
                    return;
                }
            }
        }
    };

    // pid → app_id for currently-active games.
    let mut active: AHashMap<u32, CompactString> = AHashMap::default();
    let mut last_refresh = std::time::Instant::now();
    let Ok(mut sys) = System::new() else {
        warn!("Failed to initialize process scanner");
        return;
    };

    // compio's interval handles the 5s cadence (and drift) for us; the first
    // tick is immediate, so consume it to match the previous sleep-first loop.
    let mut scan_ticks = compio::time::interval(std::time::Duration::from_secs(5));
    scan_ticks.tick().await;

    loop {
        scan_ticks.tick().await;

        // ── Weekly refresh ───────────────────────────────────────────────────
        if last_refresh.elapsed().as_secs() > 7 * 24 * 3600 {
            let entries = load_entries_with_overrides().await;
            if entries.is_empty() {
                // 304 Not-Modified or network error: keep using the existing db.
                debug!("Detectable list unchanged (304 or network error); keeping existing db");
            } else {
                match DetectableDb::rebuild(&db_path, &entries).await {
                    Ok(new_db) => {
                        info!(
                            "Refreshed detectable database ({} entries, {} exe names in FST)",
                            entries.len(),
                            new_db.fst_len()
                        );
                        db = new_db;
                    }
                    Err(e) => warn!("Failed to refresh detectable database: {e}"),
                }
            }
            last_refresh = std::time::Instant::now();
        }

        let Some((next_sys, processes)) = get_process_list_with_system(sys).await else {
            warn!("Failed to reinitialize process scanner after a scan task failure");
            return;
        };
        sys = next_sys;
        scan_once(&state, &db, &mut active, &processes).await;
    }
}

/// Single scan iteration (exposed for testing).
pub async fn scan_once(
    state: &Arc<ServerState>,
    db: &DetectableDb,
    active: &mut AHashMap<u32, CompactString>,
    processes: &[ProcessInfo],
) {
    let mut present: AHashSet<u32> = AHashSet::with_capacity(processes.len());
    let mut lost: SmallVec<[(u32, CompactString); 16]> = SmallVec::new();

    for proc in processes {
        let args_refs: SmallVec<[&str; 8]> = proc.args.iter().map(CompactString::as_str).collect();
        // Emulators launch the game image as an argument (Dolphin, PCSX2,
        // DuckStation); try path-like args when the executable itself is not
        // a detectable game.
        let matched = db.match_process(&proc.path, &args_refs).or_else(|| {
            proc.args.iter().find_map(|arg| {
                if arg.contains('/') || arg.contains('\\') {
                    db.match_process(arg, &[])
                } else {
                    None
                }
            })
        });
        if let Some((id, name)) = matched {
            present.insert(proc.pid);

            // Newly detected game.
            let already_tracked_with_same_id = active
                .get(&proc.pid)
                .is_some_and(|prev| prev.as_str() == id.as_str());
            if !already_tracked_with_same_id {
                debug!("Detected game '{}' (id={}) pid={}", name, id, proc.pid);
                let activity = json!({
                    "application_id": id,
                    "name": name,
                    "timestamps": {"start": now_ms()},
                });
                let msg = crate::types::RpcMessage {
                    cmd: "SET_ACTIVITY".into(),
                    args: Some(json!({
                        "pid": proc.pid,
                        "activity": activity,
                    })),
                    ..Default::default()
                };
                state.handle_message(0, &id, &msg).await;
            }

            active.insert(proc.pid, id);
        }
    }

    active.retain(|pid, game_id| {
        if present.contains(pid) {
            true
        } else {
            lost.push((*pid, game_id.clone()));
            false
        }
    });

    for (pid, game_id) in lost {
        debug!("Lost game pid={}", pid);
        let msg = crate::types::RpcMessage {
            cmd: "SET_ACTIVITY".into(),
            args: Some(json!({ "pid": pid, "activity": null })),
            ..Default::default()
        };
        state.handle_message(0, &game_id, &msg).await;
    }
}

/// Current Unix time in milliseconds, using [`jiff`] (panic-free).
fn now_ms() -> i64 {
    jiff::Timestamp::now().as_millisecond()
}
