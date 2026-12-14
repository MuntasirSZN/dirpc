use super::scoring::archived_score;
use super::source::{cache_dir, fst_path_for, slug};
use super::*;

pub struct DetectableDb {
    db: Database,
    /// mmap-backed FST index.  The field is *always* populated: an empty FST
    /// is a 36-byte file that parses as a `Set` with zero keys.  `contains`
    /// borrows the FST bytes via the `Set`'s `Deref` and triggers page faults
    /// lazily as pages are touched.
    ///
    /// Concurrency: the underlying file is treated as immutable for the
    /// lifetime of this handle.  `rebuild` always replaces the file via
    /// `rename(2)`, so any in-flight reader keeps observing the old inode
    /// (a valid FST) until its mmap drops.  We do **not** hold a separate
    /// `File` handle — the `Mmap` is independent of the `File` per
    /// memmap2's contract.
    fst: Set<Mmap>,
    fst_path: PathBuf,
    /// In-memory exe_name → Vec<app_id>.
    ///
    /// Bypasses the `EXES_TABLE` redb round-trip in the hot scan path.
    /// Populated from `exe_to_ids` during `ingest_entries` and reconstructed
    /// from the `EXES_TABLE` rows during `open`.
    exe_index: HashMap<CompactString, SmallVec<[CompactString; 4]>>,
}

impl DetectableDb {
    /// Open an existing redb database and load the mmap'd FST stored beside it.
    pub fn open(db_path: &std::path::Path) -> anyhow::Result<Self> {
        Self::open_with_fst(db_path, &fst_path_for(db_path))
    }

    /// Open an existing redb database and load the mmap'd FST at `fst_path`.
    ///
    /// The FST file must be a valid FST written by `rebuild_with_fst`
    /// (or any tool that produces a v3-format FST).  If the file is missing,
    /// empty, or corrupt, an empty FST is materialised at `fst_path` and
    /// used instead — except when the `EXES_TABLE` has rows: in that case
    /// the FST is rebuilt from those rows and written back atomically.
    pub fn open_with_fst(
        db_path: &std::path::Path,
        fst_path: &std::path::Path,
    ) -> anyhow::Result<Self> {
        let db = Database::open(db_path)?;
        let mut this = Self {
            db,
            fst: empty_mmap_fst(),
            fst_path: fst_path.to_path_buf(),
            exe_index: HashMap::default(),
        };
        this.load_fst_from_db()?;
        Ok(this)
    }

    /// Delete any stale database file, create a fresh one, ingest entries,
    /// and (re)build the FST beside the database.
    /// Async because it needs to create the cache directory.
    pub async fn rebuild(
        db_path: &std::path::Path,
        entries: &[DetectableEntry],
    ) -> anyhow::Result<Self> {
        let _ = compio::fs::create_dir_all(cache_dir()).await;
        Self::rebuild_with_fst(db_path, &fst_path_for(db_path), entries).await
    }

    /// Delete any stale redb file, create a fresh one, ingest entries, and
    /// (re)build the FST atomically at `fst_path`.
    ///
    /// The FST file is *replaced* via `rename(2)` from a sibling temp file;
    /// any concurrent `Mmap` of the previous FST continues to read the old
    /// inode (which is a valid FST) until it drops.  We do **not** delete
    /// the FST first: doing so would open a window during which a concurrent
    /// `open` would see an empty FST and silently miss every match.
    pub async fn rebuild_with_fst(
        db_path: &std::path::Path,
        fst_path: &std::path::Path,
        entries: &[DetectableEntry],
    ) -> anyhow::Result<Self> {
        if let Some(parent) = db_path.parent() {
            let _ = compio::fs::create_dir_all(parent).await;
        }
        let _ = compio::fs::remove_file(db_path).await;

        let db = Database::create(db_path)?;
        let mut this = Self {
            db,
            fst: empty_mmap_fst(),
            fst_path: fst_path.to_path_buf(),
            exe_index: HashMap::default(),
        };
        this.ingest_entries(entries)?;
        Ok(this)
    }

    /// `true` when no entries have been ingested yet.
    pub fn is_empty(&self) -> bool {
        self.fst.is_empty()
    }

    /// Number of unique executable names known to the FST.
    pub fn fst_len(&self) -> usize {
        self.fst.len()
    }

    /// Reconstruct all entries from the on-disk redb table.
    pub fn entries(&self) -> anyhow::Result<Vec<DetectableEntry>> {
        let read_txn: ReadTransaction = self.db.begin_read()?;
        let apps: redb::ReadOnlyTable<&str, &[u8]> = match read_txn.open_table(APPS_TABLE) {
            Ok(table) => table,
            Err(_) => return Ok(Vec::new()),
        };

        let mut entries = Vec::new();
        for item in apps.iter()? {
            let (_, value) = item?;
            let mut aligned = rkyv::util::AlignedVec::<RKYV_ALIGNMENT>::new();
            aligned.extend_from_slice(value.value());
            let archived = rkyv::access::<ArchivedDetectableEntry, rkyv::rancor::Error>(&aligned)?;
            entries.push(rkyv::deserialize::<DetectableEntry, rkyv::rancor::Error>(
                archived,
            )?);
        }
        Ok(entries)
    }

    // ── internals ─────────────────────────────────────────────────────────────

    /// Write `entries` into both redb tables, populate the in-memory
    /// `exe_index`, and write the on-disk FST (then mmap it).
    fn ingest_entries(&mut self, entries: &[DetectableEntry]) -> anyhow::Result<()> {
        // Build exe_name → Vec<app_id> with a plain AHashMap (single-threaded).
        let mut exe_to_ids: AHashMap<CompactString, SmallVec<[CompactString; 4]>> =
            AHashMap::default();

        let write_txn = self.db.begin_write()?;
        {
            let mut apps = write_txn.open_table(APPS_TABLE)?;
            let mut exes = write_txn.open_table(EXES_TABLE)?;

            for entry in entries {
                // Serialise with rkyv for zero-copy-friendly binary storage.
                let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(entry)
                    .map_err(|e| anyhow::anyhow!("rkyv serialise: {e}"))?;
                apps.insert(entry.id.as_str(), bytes.as_slice())?;

                for exe in &entry.executables {
                    exe_to_ids
                        .entry(exe.name.clone())
                        .or_default()
                        .push(entry.id.clone());
                }

                // Entries with no executables are matched by name, so
                // synthesise candidates from the name and its slug for
                // install-directory components to match.
                if entry.executables.is_empty() {
                    exe_to_ids
                        .entry(entry.name.clone())
                        .or_default()
                        .push(entry.id.clone());
                    let name_slug = slug(entry.name.as_str());
                    if !name_slug.is_empty() && name_slug.as_str() != entry.name.as_str() {
                        exe_to_ids
                            .entry(name_slug)
                            .or_default()
                            .push(entry.id.clone());
                    }
                }
            }

            for (exe_name, ids) in &exe_to_ids {
                let joined = ids
                    .iter()
                    .map(CompactString::as_str)
                    .collect::<Vec<_>>()
                    .join("\n");
                exes.insert(exe_name.as_str(), joined.as_str())?;
            }
        }
        write_txn.commit()?;

        // Populate the in-memory exe_index (bypasses EXES_TABLE in the hot path).
        {
            let pin = self.exe_index.pin();
            for (exe_name, ids) in &exe_to_ids {
                pin.insert(exe_name.clone(), ids.clone());
            }
        }

        // Build FST on disk, then mmap it.  An empty FST is a valid 36-byte
        // file; `SetBuilder` produces the exact bytes regardless of input.
        let sorted_names: Vec<Vec<u8>> = {
            let mut names: Vec<&[u8]> = exe_to_ids.keys().map(CompactString::as_bytes).collect();
            names.sort_unstable();
            names.into_iter().map(<[u8]>::to_vec).collect()
        };
        write_fst_file(&self.fst_path, &sorted_names)?;
        self.fst = load_mmap_fst(&self.fst_path)?;

        Ok(())
    }

    /// Reconstruct the in-memory exe_index and mmap the FST file.
    ///
    /// The FST file is the source of truth: if it exists and parses to a
    /// `Set` whose length matches the number of distinct exe names in the
    /// `EXES_TABLE`, we use it directly.  If the file is missing, empty,
    /// corrupt, or has a mismatched length, we rebuild it from the EXES
    /// rows and write the new FST atomically.  When the EXES table is
    /// empty (fresh install, or this is a read-only `open`) we fall back
    /// to an in-memory empty FST, which the field always represents
    /// correctly.
    fn load_fst_from_db(&mut self) -> anyhow::Result<()> {
        let read_txn: ReadTransaction = self.db.begin_read()?;

        // The table might not exist in a freshly created (but empty) database.
        let exes: redb::ReadOnlyTable<&str, &str> = match read_txn.open_table(EXES_TABLE) {
            Ok(t) => t,
            Err(_) => {
                self.fst = ensure_fst_file(&self.fst_path)?;
                return Ok(());
            }
        };

        let mut names: Vec<CompactString> = Vec::new();
        {
            let pin = self.exe_index.pin();
            for (k, v) in exes.iter()?.flatten() {
                let exe_name = CompactString::from(k.value());
                let ids: SmallVec<[CompactString; 4]> =
                    v.value().split('\n').map(CompactString::from).collect();
                pin.insert(exe_name.clone(), ids);
                names.push(exe_name);
            }
        }

        // If the on-disk FST agrees with EXES, mmap it directly.
        if let Ok(fst) = load_mmap_fst(&self.fst_path)
            && fst.len() == names.len()
        {
            self.fst = fst;
            return Ok(());
        }

        // Otherwise rebuild from EXES (handles missing file, empty file,
        // corrupt FST, or a length mismatch after a partial external edit).
        // The cost is one `SetBuilder::memory()` + one file write; this
        // path is taken at most once per (db_path, fst_path) pair.
        if !names.is_empty() {
            warn!(
                "FST at {} is stale or unreadable; rebuilding from EXES table",
                self.fst_path.display()
            );
            names.sort_unstable();
            let sorted: Vec<Vec<u8>> = names.iter().map(|n| n.as_bytes().to_vec()).collect();
            write_fst_file(&self.fst_path, &sorted)?;
        }

        self.fst = load_mmap_fst(&self.fst_path)?;
        Ok(())
    }

    // ── public hot-path ───────────────────────────────────────────────────────

    /// Return `(id, name)` of the first detectable entry that matches `path`
    /// and `args`, or `None` if no match is found.
    ///
    /// ## Hot-path hierarchy
    ///
    /// 1. **FST** — O(|name|) membership check, pure memory.  
    ///    Miss path: returns `None` immediately with no allocation or disk I/O.
    /// 2. **`exe_index`** — O(1) `papaya::HashMap` lookup, pure memory.  
    ///    Yields the candidate app IDs without touching redb at all.
    /// 3. **redb `apps` table** — only reached for confirmed hits.  
    ///    Provides the rkyv-serialised entry for argument validation.
    pub fn match_process(
        &self,
        path: &str,
        args: &[&str],
    ) -> Option<(CompactString, CompactString)> {
        let variants = path_variants(path);
        let filename = path_filename(path);
        let exact = if filename.is_empty() {
            CompactString::default()
        } else {
            let mut exact = CompactString::with_capacity(filename.len() + 1);
            exact.push('>');
            exact.push_str(filename);
            exact
        };

        if !variants
            .iter()
            .map(CompactString::as_str)
            .chain((!exact.is_empty()).then_some(exact.as_str()))
            .any(|exe_name| self.fst.contains(exe_name.as_bytes()))
        {
            return None;
        }

        let read_txn: ReadTransaction = self.db.begin_read().ok()?;
        let apps: redb::ReadOnlyTable<&str, &[u8]> = read_txn.open_table(APPS_TABLE).ok()?;
        let pin = self.exe_index.pin();
        // Several entries can share an executable name (TF2/Garry's Mod both
        // ship hl2.exe), so score every candidate instead of taking the first.
        let mut best: Option<(u32, CompactString, CompactString)> = None;

        for exe_name in variants
            .iter()
            .map(CompactString::as_str)
            .chain((!exact.is_empty()).then_some(exact.as_str()))
        {
            if !self.fst.contains(exe_name.as_bytes()) {
                continue;
            }

            if let Some(ids) = pin.get(exe_name) {
                for app_id in ids {
                    if let Ok(Some(guard)) = apps.get(app_id.as_str()) {
                        let bytes: &[u8] = guard.value();

                        // Copy into a 16-byte-aligned buffer so rkyv can access the
                        // archive safely: redb returns an internal buffer that is
                        // not guaranteed to satisfy the archived root's alignment
                        // requirement on every code path.
                        let mut aligned = rkyv::util::AlignedVec::<RKYV_ALIGNMENT>::new();
                        aligned.extend_from_slice(bytes);

                        if let Ok(archived) =
                            rkyv::access::<ArchivedDetectableEntry, rkyv::rancor::Error>(&aligned)
                            && let Some(score) = archived_score(archived, &variants, filename, args)
                            && best
                                .as_ref()
                                .is_none_or(|(best_score, _, _)| score > *best_score)
                        {
                            best = Some((
                                score,
                                CompactString::from(archived.id.as_str()),
                                CompactString::from(archived.name.as_str()),
                            ));
                        }
                    }
                }
            }
        }

        best.map(|(_, id, name)| (id, name))
    }
}

/// Alignment required for the rkyv archived root.
///
/// rkyv's `access` function requires the buffer to be aligned to at least the
/// archived struct's alignment.  16 bytes covers all primitive types (including
/// potential future SIMD fields) without waste.
const RKYV_ALIGNMENT: usize = 16;

/// Build a fresh in-memory empty `Set<Mmap>` for the field's initial value.
///
/// `Mmap` is not `Clone`, so we cannot share a single instance; instead we
/// reconstruct one from the canonical empty-FST v3 bytes (36 bytes).  This
/// is constant-time — one tiny anonymous mmap and one `Set::new` parse —
/// and only runs once per `open`/`rebuild`, never on the hot path.
fn empty_mmap_fst() -> Set<Mmap> {
    let bytes: Vec<u8> = fst::SetBuilder::memory()
        .into_inner()
        .expect("empty SetBuilder::memory into_inner");
    debug_assert!(bytes.len() >= 36, "empty FST shorter than v3 header");
    let mut mm = memmap2::MmapMut::map_anon(bytes.len()).expect("allocate empty FST backing");
    mm[..bytes.len()].copy_from_slice(&bytes);
    let mm = mm
        .make_read_only()
        .expect("freeze empty FST backing as read-only");
    Set::new(mm).expect("parse empty FST backing")
}

/// Make sure `path` contains a parseable FST file.  If the file is missing
/// or empty, write an empty FST (36 bytes) to it.  On a parse error we do
/// *not* overwrite: the caller decides whether to rebuild from EXES.
fn ensure_fst_file(path: &std::path::Path) -> anyhow::Result<Set<Mmap>> {
    if let Ok(fst) = load_mmap_fst(path) {
        return Ok(fst);
    }
    if path.exists() && path.metadata()?.len() > 0 {
        // Non-empty but unparsable — leave it alone; the caller will
        // rebuild from EXES and rename over it.
        return Err(anyhow::anyhow!(
            "FST at {} is not parseable",
            path.display()
        ));
    }
    write_fst_file(path, &[])?;
    load_mmap_fst(path)
}

/// Serialise an FST containing exactly `keys` to `path`, atomically.
///
/// Writes to `<path>.<pid>.<nanos>.tmp` first, flushes the writer, then
/// `rename(2)`s over `path`.  The rename is the only synchronisation point
/// with other readers: any concurrent `Mmap` of the previous FST continues
/// to read the old inode (which is a valid FST) until it drops.
///
/// **Durability note.** We do not `fsync(2)` the data file or its parent
/// directory.  On a power loss between `flush` and `rename` the rename may
/// not survive, leaving the on-disk FST empty or missing; the next `open`
/// detects that and rebuilds from the redb `EXES_TABLE`.  This is
/// acceptable for a cache: correctness is preserved at the cost of one
/// slower startup.  Callers that need a durable FST can `sync_all()` the
/// file before `rename`.
fn write_fst_file(path: &std::path::Path, keys: &[Vec<u8>]) -> anyhow::Result<()> {
    use std::fs::File;
    use std::io::{BufWriter, Write as _};

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let tmp = unique_tmp_sibling(path);
    {
        let file = File::create(&tmp)?;
        let mut writer = BufWriter::new(file);
        {
            let mut builder = fst::SetBuilder::new(&mut writer)
                .map_err(|e| anyhow::anyhow!("fst SetBuilder::new: {e}"))?;
            for k in keys {
                builder
                    .insert(k.as_slice())
                    .map_err(|e| anyhow::anyhow!("fst insert: {e}"))?;
            }
            builder
                .finish()
                .map_err(|e| anyhow::anyhow!("fst finish: {e}"))?;
        }
        writer.flush()?;
    }

    // Atomic replace: either succeeds completely (old file is gone) or
    // fails without modifying `path`.  Old inodes stay alive via any
    // concurrent `Mmap`.
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn unique_tmp_sibling(path: &std::path::Path) -> PathBuf {
    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    name.push(format!(".{pid}.{nanos}.tmp"));
    path.with_file_name(name)
}

/// Memory-map the FST file at `path` and wrap it in a `Set<Mmap>`.
///
/// Returns `Err` for every expected failure: missing file, zero-byte file,
/// or a file whose contents are not a parseable FST.  On success the
/// kernel is asked to optimise for random access (`MADV_RANDOM`) — our
/// hot path is a sequence of point lookups, so read-ahead would be pure
/// waste.
///
/// # Safety justification
///
/// `MmapOptions::map` is `unsafe` because the kernel cannot, on its own,
/// prevent a process that holds a writable file descriptor from mutating
/// the bytes underneath a reader.  The contract is upheld here:
///   1. The file is opened read-only via `File::open`; no writer fd exists
///      in this process.
///   2. `write_fst_file` always replaces the file via `rename(2)`, so any
///      stale mmap keeps reading the old inode (a valid FST) until it
///      drops.  Per memmap2's contract, the `Mmap` is independent of the
///      `File` — closing the `File` after `map()` does not invalidate the
///      mapping.
fn load_mmap_fst(path: &std::path::Path) -> anyhow::Result<Set<Mmap>> {
    use std::fs::File;

    let file = File::open(path).map_err(|e| anyhow::anyhow!("open {}: {e}", path.display()))?;
    let len = file
        .metadata()
        .map_err(|e| anyhow::anyhow!("stat {}: {e}", path.display()))?
        .len();
    if len == 0 {
        return Err(anyhow::anyhow!("FST at {} is empty", path.display()));
    }

    // SAFETY: see function-level justification.
    let mmap = unsafe { memmap2::MmapOptions::new().map(&file) }
        .map_err(|e| anyhow::anyhow!("mmap {}: {e}", path.display()))?;

    // Hot-path lookups are point queries with no temporal locality between
    // them, so advise the kernel accordingly.  Ignore the result: the
    // platform may not support this advice, and it is purely a hint.
    let _ = mmap.advise(memmap2::Advice::Random);

    Set::new(mmap).map_err(|e| anyhow::anyhow!("parse FST at {}: {e}", path.display()))
}

// ─── Helper: zero-copy match against an archived entry ───────────────────────
