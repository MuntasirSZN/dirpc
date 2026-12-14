use super::*;

/// Platform-specific cache directory for dirpc.
pub(super) fn cache_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());

    #[cfg(not(windows))]
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::home_dir().unwrap_or_else(|| "/tmp".into());
            home.join(".cache")
        });

    base.join("dirpc")
}

pub(crate) fn cache_db_path() -> PathBuf {
    cache_dir().join("detectable.redb")
}

/// FST path paired with a redb database. Keeping it a sibling of the database
/// means independent databases (tests, embedded consumers) never share an FST
/// file; for the production cache this resolves to `detectable.fst` as before.
pub(super) fn fst_path_for(db_path: &std::path::Path) -> PathBuf {
    db_path.with_extension("fst")
}

/// User-provided detectable entries (same JSON shape as Discord's API).
pub(crate) fn override_path() -> PathBuf {
    cache_dir().join("detectable_override.json")
}

/// Read the user's detection overrides. A malformed file is ignored with a
/// warning rather than disabling detection entirely.
pub(crate) fn load_overrides() -> Vec<DetectableEntry> {
    let Ok(bytes) = std::fs::read(override_path()) else {
        return Vec::new();
    };
    match serde_json::from_slice::<Vec<DetectableEntry>>(&bytes) {
        Ok(entries) => entries,
        Err(e) => {
            warn!("Invalid detection overrides in {:?}: {e}", override_path());
            Vec::new()
        }
    }
}

/// Apply overrides by application id: existing entries are replaced, new ids
/// are appended.
pub(crate) fn apply_overrides(entries: &mut Vec<DetectableEntry>, overrides: Vec<DetectableEntry>) {
    for override_entry in overrides {
        let position = entries
            .iter()
            .position(|entry| entry.id == override_entry.id);
        match position {
            // An override with no executables removes the entry, so users can
            // unregister games they do not want detected.
            Some(index) if override_entry.executables.is_empty() => {
                entries.remove(index);
            }
            Some(index) => entries[index] = override_entry,
            None if !override_entry.executables.is_empty() => {
                entries.push(override_entry);
            }
            None => {}
        }
    }
}

/// Lowercase alphanumeric slug of a game name or path component, used to
/// match install directories whose names differ in spacing/punctuation.
pub(super) fn slug(text: &str) -> CompactString {
    let mut out = CompactString::default();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            out.extend(ch.to_lowercase());
        }
    }
    out
}

/// Fetch the Discord list and fold in the user's overrides.
pub(crate) async fn load_entries_with_overrides() -> Vec<DetectableEntry> {
    let mut entries = load_detectable_entries().await;
    let overrides = load_overrides();
    apply_overrides(&mut entries, overrides);
    entries
}

fn cache_etag_path() -> PathBuf {
    cache_dir().join("detectable.etag")
}

async fn read_etag() -> Option<String> {
    let bytes = compio::fs::read(cache_etag_path()).await.ok()?;
    String::from_utf8(bytes).ok()
}

async fn save_etag(etag: &str) {
    let _ = compio::fs::create_dir_all(cache_dir()).await;
    let _ = compio::fs::write(cache_etag_path(), etag.as_bytes().to_vec()).await;
}

// ─── Network fetch ───────────────────────────────────────────────────────────

/// Build a TLS config that validates against the OS trust store.
///
/// Passing an explicit `CryptoProvider` and verifier avoids relying on rustls'
/// process-wide default, which is ambiguous when several crates enable it.
pub(crate) fn platform_tls_config() -> anyhow::Result<Arc<compio::rustls::ClientConfig>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let verifier = Arc::new(rustls_platform_verifier::Verifier::new(provider.clone())?);
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"h2".into(), b"http/1.1".into()];
    Ok(Arc::new(config))
}

/// Fetch the detectable list from Discord's API, honouring a stored ETag.
///
/// Returns `Ok(None)` when the server replies 304 Not Modified.
/// Returns `Ok(Some((entries, etag)))` on 200 OK.
async fn fetch_detectable(
    etag: Option<&str>,
) -> anyhow::Result<Option<(Vec<DetectableEntry>, Option<String>)>> {
    let client = cyper::ClientBuilder::new()
        .use_rustls(platform_tls_config()?)
        // Discord serves the detectable list with `Content-Encoding: br` over
        // HTTP/2; let cyper advertise and transparently decode both.
        .brotli(true)
        .gzip(true)
        .build()?;
    let mut req = client.get(DETECTABLE_URL)?.header(
        "User-Agent",
        concat!(clap::crate_name!(), "/", clap::crate_version!()),
    )?;

    if let Some(tag) = etag {
        req = req.header("If-None-Match", tag)?;
    }

    let resp = compio::time::timeout(Duration::from_secs(30), req.send()).await??;
    let status = resp.status();

    if status.as_u16() == 304 {
        return Ok(None);
    }

    let new_etag = resp
        .headers()
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);

    let body = resp.bytes().await?;
    if !status.is_success() {
        let body_preview = String::from_utf8_lossy(&body);
        anyhow::bail!(
            "detectable API request failed with status {status}: {}",
            compact_whitespace_preview(&body_preview, 200)
        );
    }

    let entries = parse_detectable_entries(&body)?;

    Ok(Some((entries, new_etag)))
}

pub(super) fn parse_detectable_entries(body: &[u8]) -> anyhow::Result<Vec<DetectableEntry>> {
    if let Ok(entries) = serde_json::from_slice::<Vec<DetectableEntry>>(body) {
        return Ok(entries);
    }

    #[derive(Deserialize)]
    struct WrappedApplications {
        applications: Vec<DetectableEntry>,
    }

    if let Ok(wrapped) = serde_json::from_slice::<WrappedApplications>(body) {
        return Ok(wrapped.applications);
    }

    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(body)
        && let Some(entries) = parse_entries_from_value(&value)
    {
        return Ok(entries);
    }

    anyhow::bail!(
        "unexpected detectable API payload shape ({})",
        describe_payload_shape(body)
    )
}

fn parse_entries_from_value(value: &serde_json::Value) -> Option<Vec<DetectableEntry>> {
    match value {
        serde_json::Value::Array(items) => parse_entries_from_array(items),
        serde_json::Value::Object(map) => {
            for key in ["applications", "data", "results"] {
                if let Some(child) = map.get(key)
                    && let Some(entries) = parse_entries_from_value(child)
                {
                    return Some(entries);
                }
            }

            for child in map.values() {
                if let Some(entries) = parse_entries_from_value(child) {
                    return Some(entries);
                }
            }

            None
        }
        _ => None,
    }
}

fn parse_entries_from_array(items: &[serde_json::Value]) -> Option<Vec<DetectableEntry>> {
    let entries: Vec<DetectableEntry> = items
        .iter()
        .filter_map(|item| DetectableEntry::deserialize(item).ok())
        .collect();

    if items.is_empty() || !entries.is_empty() {
        Some(entries)
    } else {
        None
    }
}

fn describe_payload_shape(body: &[u8]) -> String {
    match serde_json::from_slice::<serde_json::Value>(body) {
        Ok(serde_json::Value::Array(values)) => {
            let mut msg = format!("top-level array(len={})", values.len());
            if let Some(first) = values.first() {
                let _ = write!(msg, ", first={}", describe_json_value(first));
            }
            msg
        }
        Ok(serde_json::Value::Object(map)) => {
            let keys: BTreeSet<_> = map.keys().map(String::as_str).collect();
            let mut msg = format!("top-level object(keys={:?})", keys);
            for key in ["applications", "data", "results"] {
                if let Some(child) = map.get(key) {
                    let _ = write!(msg, ", {key}={}", describe_json_value(child));
                }
            }
            msg
        }
        Ok(other) => format!("top-level {}", describe_json_value(&other)),
        Err(_) => {
            let preview = String::from_utf8_lossy(body).to_string();
            format!(
                "non-JSON response preview={:?}",
                compact_whitespace_preview(&preview, 200)
            )
        }
    }
}

fn describe_json_value(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => "null".to_owned(),
        serde_json::Value::Bool(_) => "boolean".to_owned(),
        serde_json::Value::Number(_) => "number".to_owned(),
        serde_json::Value::String(_) => "string".to_owned(),
        serde_json::Value::Array(items) => format!("array(len={})", items.len()),
        serde_json::Value::Object(map) => {
            let keys: BTreeSet<_> = map.keys().map(String::as_str).collect();
            format!("object(keys={keys:?})")
        }
    }
}

fn compact_whitespace_preview(input: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }

    let mut out = String::new();
    let mut chars_used = 0;

    for token in input.split_whitespace() {
        if !out.is_empty() {
            if chars_used >= max_chars {
                break;
            }
            out.push(' ');
            chars_used += 1;
        }

        for ch in token.chars() {
            if chars_used >= max_chars {
                break;
            }
            out.push(ch);
            chars_used += 1;
        }
    }

    out
}

/// Fetch a fresh detectable entries list from Discord (or return empty on failure).
///
/// Unlike the old `load_detectable`, this does **not** manage the on-disk cache
/// itself – the caller (`DetectableDb`) is responsible for persistence.
pub(crate) async fn load_detectable_entries() -> Vec<DetectableEntry> {
    let etag = read_etag().await;

    match fetch_detectable(etag.as_deref()).await {
        Ok(None) => {
            // 304 – caller will use existing redb data.
            vec![]
        }
        Ok(Some((entries, new_etag))) => {
            if let Some(tag) = new_etag.as_deref() {
                save_etag(tag).await;
            }
            entries
        }
        Err(e) => {
            warn!("Failed to fetch detectable list: {e}");
            vec![]
        }
    }
}

// ─── DetectableDb ────────────────────────────────────────────────────────────
