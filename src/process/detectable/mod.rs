#![allow(unused_imports)]
pub(crate) use crate::HashMap;
pub(crate) use std::path::PathBuf;
pub(crate) use std::sync::Arc;
pub(crate) use std::time::Duration;
pub(crate) use std::{collections::BTreeSet, fmt::Write as _};

pub(crate) use ahash::AHashMap;
pub(crate) use compact_str::CompactString;
pub(crate) use fst::Set;
pub(crate) use memmap2::Mmap;
pub(crate) use redb::{
    Database, ReadTransaction, ReadableDatabase, ReadableTable, TableDefinition,
};
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use smallvec::SmallVec;
pub(crate) use tracing::warn;

/// One executable entry inside a detectable game record.
#[derive(
    Debug,
    Clone,
    Deserialize,
    Serialize,
    PartialEq,
    rkyv::Archive,
    rkyv::Serialize,
    rkyv::Deserialize,
)]
pub struct Executable {
    pub name: CompactString,
    #[serde(default)]
    pub is_launcher: bool,
    /// Optional required command-line arguments.
    #[serde(default)]
    pub arguments: Option<SmallVec<[CompactString; 2]>>,
    #[serde(default)]
    pub os: Option<CompactString>,
}

/// A detectable game/application record.
#[derive(
    Debug, Clone, Deserialize, Serialize, rkyv::Archive, rkyv::Serialize, rkyv::Deserialize,
)]
pub struct DetectableEntry {
    pub id: CompactString,
    pub name: CompactString,
    pub executables: SmallVec<[Executable; 2]>,
}

/// Discord's detectable-applications endpoint.
const DETECTABLE_URL: &str = "https://discord.com/api/v10/applications/detectable";

/// redb table: app_id → rkyv-serialised `DetectableEntry` bytes.
const APPS_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("apps");

/// redb table: exe_name → newline-separated list of app IDs.
const EXES_TABLE: TableDefinition<&str, &str> = TableDefinition::new("exes");

// ─── Cache paths ─────────────────────────────────────────────────────────────

mod db;
mod scoring;
mod source;

pub use db::DetectableDb;
pub use scoring::{match_process, path_filename, path_variants, strip_64_suffix};
pub(crate) use source::{
    apply_overrides, cache_db_path, load_entries_with_overrides, load_overrides,
    platform_tls_config,
};

#[cfg(test)]
mod tests {
    use super::DETECTABLE_URL;
    use super::scoring::{arg_present, match_process, path_variants};
    use super::source::{apply_overrides, parse_detectable_entries, slug};

    #[test]
    fn override_with_no_executables_removes_entry() {
        let mut entries = parse_detectable_entries(
            br#"[{"id":"1","name":"Keep Me Not","executables":[{"name":"x"}]}]"#,
        )
        .unwrap();
        let overrides =
            parse_detectable_entries(br#"[{"id":"1","name":"Keep Me Not","executables":[]}]"#)
                .unwrap();
        apply_overrides(&mut entries, overrides);
        assert!(entries.is_empty());
    }

    #[test]
    fn scoring_prefers_entry_named_in_path() {
        // TF2 and Garry's Mod both ship hl2.exe; the install directory breaks the tie.
        let entries = parse_detectable_entries(
            br#"[
                {"id":"gmod","name":"Garry's Mod","executables":[{"name":"hl2.exe"}]},
                {"id":"tf2","name":"Team Fortress 2","executables":[{"name":"hl2.exe"}]}
            ]"#,
        )
        .unwrap();
        let hit = match_process(
            "/steam/steamapps/common/Team Fortress 2/bin/hl2.exe",
            &[],
            &entries,
        )
        .expect("tf2 path should match");
        assert_eq!(hit.id.as_str(), "tf2");
    }

    #[test]
    fn entries_without_executables_match_by_directory_slug() {
        let entries = parse_detectable_entries(
            br#"[{"id":"fh6","name":"Forza Horizon 6","executables":[]}]"#,
        )
        .unwrap();
        let hit = match_process(
            "/steam/steamapps/common/ForzaHorizon6/ForzaHorizon6.exe",
            &[],
            &entries,
        )
        .expect("install dir slug should match");
        assert_eq!(hit.id.as_str(), "fh6");
    }

    #[test]
    fn required_args_match_switches_and_path_basenames() {
        assert!(arg_present(
            "--user-data-dir",
            &["--user-data-dir=/tmp/profile"]
        ));
        assert!(arg_present("csgo", &["/games/csgo/csgo.exe"]));
        assert!(arg_present("--exact", &["--exact"]));
        assert!(!arg_present("--missing", &["--other=value"]));
    }

    #[test]
    fn overrides_replace_by_id_and_add_new_entries() {
        let mut entries = parse_detectable_entries(
            br#"[{"id":"1","name":"Old","executables":[{"name":"old"}]}]"#,
        )
        .unwrap();
        let overrides = parse_detectable_entries(
            br#"[{"id":"1","name":"New","executables":[{"name":"new"}]},{"id":"2","name":"Custom","executables":[{"name":"custom"}]}]"#,
        )
        .unwrap();

        apply_overrides(&mut entries, overrides);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name.as_str(), "New");
        assert_eq!(entries[1].name.as_str(), "Custom");
    }

    #[test]
    fn path_variants_strip_platform_identifiers() {
        let variants = path_variants("/games/hl_linux");
        assert!(variants.iter().any(|variant| variant.as_str() == "hl"));
        let variants = path_variants("Factorio.exe");
        assert!(
            variants
                .iter()
                .any(|variant| variant.as_str() == "Factorio")
        );
        let variants = path_variants("/games/BG3/BG3.exe");
        assert!(variants.iter().any(|variant| variant.as_str() == "bg3.exe"));
        let variants = path_variants("/home/me/.wine/drive_c/Program Files/Game/game.exe");
        assert!(
            variants
                .iter()
                .any(|variant| variant.as_str() == "Program Files")
        );
    }

    #[test]
    fn detectable_url_uses_discord_v10_api() {
        assert_eq!(
            DETECTABLE_URL,
            "https://discord.com/api/v10/applications/detectable"
        );
    }

    #[test]
    fn parse_detectable_entries_accepts_array_payload() {
        let body =
            br#"[{"id":"1","name":"Game","executables":[{"name":"game","is_launcher":false}]}]"#;
        let entries = parse_detectable_entries(body).expect("array payload should parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "1");
    }

    #[test]
    fn parse_detectable_entries_accepts_wrapped_payload() {
        let body = br#"{"applications":[{"id":"1","name":"Game","executables":[{"name":"game","is_launcher":false}]}]}"#;
        let entries = parse_detectable_entries(body).expect("wrapped payload should parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "1");
    }

    #[test]
    fn parse_detectable_entries_accepts_data_applications_payload() {
        let body = br#"{"data":{"applications":[{"id":"1","name":"Game","executables":[{"name":"game","is_launcher":false}]}]}}"#;
        let entries =
            parse_detectable_entries(body).expect("data.applications payload should parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "1");
    }

    #[test]
    fn parse_detectable_entries_accepts_results_payload() {
        let body = br#"{"results":[{"id":"1","name":"Game","executables":[{"name":"game","is_launcher":false}]}],"total":1}"#;
        let entries = parse_detectable_entries(body).expect("results payload should parse");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "1");
    }

    #[test]
    fn parse_detectable_entries_reports_unexpected_shape_details() {
        let body = br#"{"payload":{"items":[{"slug":"game"}]}}"#;
        let err = parse_detectable_entries(body).expect_err("payload should fail to parse");
        let msg = err.to_string();
        assert!(msg.contains("unexpected detectable API payload shape"));
        assert!(msg.contains(r#"top-level object(keys={"payload"})"#));
    }

    #[test]
    fn parse_detectable_entries_skips_invalid_array_items() {
        let body = br#"[
            {"id":"1","name":"Game","executables":[{"name":"game","is_launcher":false}]},
            {"id":"broken","name":"Broken","executables":"invalid"},
            {"id":"2","name":"Game2","executables":[{"name":"game2","is_launcher":false}]}
        ]"#;
        let entries = parse_detectable_entries(body).expect("valid entries should still parse");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "1");
        assert_eq!(entries[1].id, "2");
    }
}
