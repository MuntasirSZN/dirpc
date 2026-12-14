use super::source::slug;
use super::*;

pub(super) fn arg_present(required: &str, args: &[&str]) -> bool {
    args.iter().any(|arg| {
        arg == &required
            || arg
                .strip_prefix(required)
                .is_some_and(|rest| rest.starts_with('='))
            || arg.rsplit(['/', '\\']).next().is_some_and(|base| {
                let base = strip_64_suffix(base);
                let cleaned = ["_linux", "_osx", ".exe"]
                    .iter()
                    .find_map(|marker| base.strip_suffix(marker))
                    .unwrap_or(base);
                cleaned == required
            })
    })
}

fn entry_name_bonus(name: &str, variants: &[CompactString]) -> u32 {
    let name_slug = slug(name);
    if variants
        .iter()
        .any(|v| v.as_str() == name || *v == name_slug)
    {
        50
    } else {
        0
    }
}

/// Match an executable name against the path variants. Returns the name
/// without the `>` marker and whether it was an exact (`>`) match.
fn exe_match<'a>(
    exe_name: &'a str,
    filename: &str,
    variants: &[CompactString],
) -> Option<(&'a str, bool)> {
    if let Some(rest) = exe_name.strip_prefix('>') {
        (rest == filename).then_some((rest, true))
    } else if variants.iter().any(|v| v.as_str() == exe_name) {
        Some((exe_name, false))
    } else {
        None
    }
}

/// Score an archived entry against a process, `None` for no match. Higher is
/// more specific: exact (`>`) names beat loose ones, satisfied required
/// arguments beat none, longer executable names beat shorter ones, and an
/// entry whose name appears in the path beats one that merely shares an exe.
pub(super) fn archived_score(
    archived: &ArchivedDetectableEntry,
    variants: &[CompactString],
    filename: &str,
    args: &[&str],
) -> Option<u32> {
    // Pick up a name-based bonus shared by every executable below.
    let name_bonus = entry_name_bonus(archived.name.as_str(), variants);

    // Entries without executables are matched by name/slug candidates that
    // were synthesised into the index at ingest time.
    if archived.executables.is_empty() {
        return (name_bonus > 0).then_some(30);
    }

    let mut best: Option<u32> = None;
    for exe in archived.executables.iter() {
        let exe_name: &str = &exe.name;
        let Some((_, exact)) = exe_match(exe_name, filename, variants) else {
            continue;
        };

        let required_count = match &exe.arguments {
            rkyv::option::ArchivedOption::None => 0,
            rkyv::option::ArchivedOption::Some(required) => {
                if !required.iter().all(|ra| arg_present(ra.as_str(), args)) {
                    continue;
                }
                required.len() as u32
            }
        };

        let mut score = name_bonus + required_count * 10 + exe_name.len().min(40) as u32;
        if exact {
            score += 100;
        }
        if best.is_none_or(|current| score > current) {
            best = Some(score);
        }
    }

    best
}

/// Generate candidate comparison strings from a process path.
///
/// Produces up to 4 trailing path components joined with `/`, plus de-64-bit-ified
/// variants of each, to match entries like `csgo`, `game/csgo`, `hl2/game/csgo`, …
///
/// Builds the longest suffix once and derives shorter suffixes as substrings,
/// eliminating repeated `join("/")` heap allocations.
pub fn path_variants(path: &str) -> SmallVec<[CompactString; 16]> {
    // Support both Unix `/` and Windows `\` separators.
    let parts: SmallVec<[&str; 16]> = path.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    let mut variants: SmallVec<[CompactString; 16]> = SmallVec::new();

    let start = if parts.len() > 4 { parts.len() - 4 } else { 0 };

    // Wine and Steam/Proton prefix the real game path with several components.
    // Add the directory right after `drive_c` / `common`, but only when it is
    // far enough back that the trailing-window loop below would not produce it.
    for (index, part) in parts.iter().enumerate() {
        if (*part == "drive_c" || *part == "common")
            && parts.len().saturating_sub(index + 1) >= 3
            && let Some(next) = parts.get(index + 1)
        {
            variants.push(CompactString::from(*next));
        }
    }

    if start >= parts.len() {
        return variants;
    }

    // Build the longest suffix once; derive shorter suffixes as substrings.
    let full = parts[start..].join("/");
    let mut offset = 0;
    for _ in start..parts.len() {
        let suffix = &full[offset..];
        variants.push(CompactString::from(suffix));
        // All 64-bit suffixes end with "64"; skip when impossible.
        if suffix.ends_with("64") {
            let cleaned = strip_64_suffix(suffix);
            if cleaned.len() < suffix.len() {
                variants.push(CompactString::from(cleaned));
            }
        }
        // Strip platform identifiers before matching native Linux/macOS games.
        for marker in ["_linux", "_osx", ".exe"] {
            if let Some(cleaned) = suffix.strip_suffix(marker) {
                variants.push(CompactString::from(cleaned));
            }
        }
        // Discord's detectable names are usually lowercase, while Wine/Proton
        // and Linux paths often preserve the game's original casing (arrpc
        // #30, #33, #45, #63, #74, #103, #113, #127, #138, #150, #176).
        // Only pay for this when the path actually contains uppercase bytes.
        if !suffix.contains('/') && suffix.bytes().any(|byte| byte.is_ascii_uppercase()) {
            variants.push(CompactString::from(suffix.to_ascii_lowercase()));
        }
        // Advance past the next '/' separator to get the next shorter suffix.
        if let Some(pos) = suffix.find('/') {
            offset += pos + 1;
        }
    }

    // Install-directory components (parent/grandparent) as standalone
    // candidates, plus their slugs. This finds entries with no executables,
    // which are matched by directory name.
    let dir_components = [
        parts
            .len()
            .checked_sub(2)
            .and_then(|index| parts.get(index)),
        parts
            .len()
            .checked_sub(3)
            .and_then(|index| parts.get(index)),
    ];
    for component in dir_components.into_iter().flatten() {
        variants.push(CompactString::from(*component));
        if component.is_ascii() {
            let component_slug: CompactString = component
                .bytes()
                .filter(|byte| byte.is_ascii_alphanumeric())
                .map(|byte| byte.to_ascii_lowercase() as char)
                .collect();
            if component_slug.as_str() != *component {
                variants.push(component_slug);
            }
        }
    }

    variants
}

/// Remove common 64-bit marker suffixes from a name.
///
/// Returns a subslice of the input with zero allocation.
/// Checks only at the end of the string so names like "base64encoder" are
/// left intact.
///
/// Uses direct byte comparisons instead of `str::strip_suffix` to avoid
/// going through the stdlib pattern-matching machinery (`strip_suffix_of`
/// → `ends_with` → `eq<u8>`), which produces variable codegen across
/// different rustc versions. The `.x64` case uses a 4-byte slice
/// comparison so LLVM can lower it to a single u32 load + compare.
#[inline]
pub fn strip_64_suffix(name: &str) -> &str {
    let b = name.as_bytes();
    let len = b.len();

    // Most-specific suffix first: ".x64" (4 chars).
    // Slice equality lets LLVM emit a single 4-byte comparison,
    // avoiding the multiple individual byte loads of a match+guard.
    if len >= 4 && b[len - 4..] == *b".x64" {
        return &name[..len - 4];
    }

    // All remaining suffixes end with "64", so bail early otherwise.
    if len < 2 || b[len - 2] != b'6' || b[len - 1] != b'4' {
        return name;
    }

    // "x64" or "_64" (3 chars)
    if len >= 3 && (b[len - 3] == b'x' || b[len - 3] == b'_') {
        return &name[..len - 3];
    }

    // Bare "64" catch-all.
    &name[..len - 2]
}

/// Extract the last path component from a Unix or Windows path.
///
/// Returns an empty string for paths that consist entirely of separators,
/// and the full path unchanged when no separator is present.
pub fn path_filename(path: &str) -> &str {
    let bytes = path.as_bytes();
    // Skip trailing separators from the end.
    let mut end = bytes.len();
    while end > 0 && matches!(bytes[end - 1], b'/' | b'\\') {
        end -= 1;
    }
    if end == 0 {
        return "";
    }
    // Scan backwards to find the separator before the filename.
    let mut start = end;
    while start > 0 && !matches!(bytes[start - 1], b'/' | b'\\') {
        start -= 1;
    }
    &path[start..end]
}

/// Return the first `DetectableEntry` whose executable list matches `path` / `args`.
pub fn match_process<'a>(
    path: &str,
    args: &[&str],
    entries: &'a [DetectableEntry],
) -> Option<&'a DetectableEntry> {
    let variants = path_variants(path);
    let filename = path_filename(path);

    // Same scoring as the database path in `archived_score`.
    let mut best: Option<(u32, &DetectableEntry)> = None;
    for entry in entries {
        let name_bonus = entry_name_bonus(entry.name.as_str(), &variants);

        if entry.executables.is_empty() {
            if name_bonus > 0 && best.is_none_or(|(score, _)| 30 > score) {
                best = Some((30, entry));
            }
            continue;
        }

        for exe in &entry.executables {
            let Some((_, exact)) = exe_match(&exe.name, filename, &variants) else {
                continue;
            };

            let mut score = name_bonus + exe.name.len().min(40) as u32;
            if exact {
                score += 100;
            }
            if let Some(required_args) = &exe.arguments {
                if !required_args
                    .iter()
                    .all(|ra| arg_present(ra.as_str(), args))
                {
                    continue;
                }
                score += required_args.len() as u32 * 10;
            }

            if best.is_none_or(|(best_score, _)| score > best_score) {
                best = Some((score, entry));
            }
        }
    }

    best.map(|(_, entry)| entry)
}
