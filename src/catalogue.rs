//! The catalogue store: a `boudoir-catalogue/1` manifest
//! plus one canonical-JSON file per enrolled template
//! under `templates/`.
//!
//! Governance law, enforced here rather than in the tool
//! layer:
//!
//! - Every enrolled document is freeze-verified against
//!   the manifest on every read. A tampered document is a
//!   refusal (`BDR-FREEZE`), never a warning.
//! - Enrolment requires manifest-grade provenance and a
//!   Bloch content label (`nsfw` | `nsfw-pure` | `sfw`); an
//!   unprovenanced template is refused by name
//!   (`BDR-PROVENANCE`).
//! - A pending entry is a named slot for a source that
//!   has not landed. It lists honestly, refuses by name
//!   on read (`BDR-PENDING`), and is fulfilled — never
//!   silently replaced — by an enrolment of the same id
//!   and family.
//! - Enrolment re-validates the whole catalogue after
//!   writing and rolls back on any failure, so the store
//!   is never left holding a state its own census rejects.
//! - Replacement is enrolment's governed sibling, not an
//!   overwrite: it governs an already-enrolled cell,
//!   refuses a missing id or a pending slot by name, may
//!   not change the cell's family, format, path, or Bloch
//!   label, and runs the same snapshot / census / rollback
//!   transaction. A document that already freezes to the
//!   recorded freeze is a no-op.
//! - Instance kinds (V2) enrol only against an
//!   already-enrolled base structure: the store resolves
//!   the document's `base_template` reference, refuses
//!   by name when it is absent (`BDR-NOTFOUND`) or
//!   pending (`BDR-PENDING`), refuses on a freeze
//!   mismatch between the named and the recorded base
//!   (`BDR-FREEZE`), and runs the relational field law
//!   against the base document itself. The census
//!   re-runs the same law, so a base that moves under
//!   its instances is a census failure, not a silent
//!   drift.
//! - The drama family (Owner ruling 2026-12-01)
//!   enrols by content reference: a drama template
//!   carries its schema embedded, and the store
//!   resolves the enrolled structure whose
//!   `format_id` the template's format names —
//!   absent structure `BDR-NOTFOUND`, pending
//!   structure `BDR-PENDING`, embedded schema
//!   drifted from the structure of record
//!   `BDR-FREEZE` — then runs the episode field law
//!   against that schema.
//! - Cookbooks (the cookbook fold, Owner ruling
//!   2026-12-01) carry a second reference set: their
//!   declared `links[]` resolve against enrolled
//!   `link-record/1` documents under the same three
//!   refusals, and every step must name a declared
//!   link. The census re-runs that law too.
//! - The haptics family (OpenBLE × ache alignment,
//!   tranche G2) enrols by the shared instance law
//!   with one exception: its structure document
//!   (`haptic-template/1`, `kind: "structure"`) is
//!   itself of the instance format and enrols against
//!   nothing — it is the base its instances name.
//! - The game-declaration format (tranche G4) shares
//!   that exception for its own structure, and its
//!   declarations carry a second reference set: the
//!   cited `game_profile` resolves against the
//!   enrolled game-profile instance under the same
//!   three refusals, and the binding law runs against
//!   the resolved profile. The census re-runs that
//!   law too.
//! - The device-profile format (generic-BLE tranche
//!   T5) shares the structure exception for its own
//!   structure. Its instances carry no second
//!   reference set: the profile freeze they record
//!   covers the concrete anchor the document
//!   deliberately omits, and is discharged at
//!   ache-side bind, not here.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::canonical::to_canonical_json;
use crate::error::{BdrError, BdrResult};
use crate::garment;
use crate::native;

pub const MANIFEST_FORMAT: &str = "boudoir-catalogue/1";
pub const FAMILIES: [&str; 17] = [
    "clothing",
    "clothing-build",
    "expression",
    "character-spec",
    "interaction",
    "evidence",
    "drama",
    "cookbook",
    "skill",
    "manga",
    "game-pattern",
    "kotama-style",
    "style-template",
    "character-construction",
    "scene-template",
    "haptics",
    "harness",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub family: String,
    pub format: String,
    pub path: Option<String>,
    pub sha256: Option<String>,
    pub content_label: String,
    pub status: String,
    pub provenance: Value,
    pub pending_source: Option<String>,
}

impl Entry {
    pub fn to_value(&self) -> Value {
        json!({
            "id": self.id,
            "family": self.family,
            "format": self.format,
            "path": self.path,
            "sha256": self.sha256,
            "content_label": self.content_label,
            "status": self.status,
            "provenance": self.provenance,
            "pending_source": self.pending_source,
        })
    }

    fn from_value(value: &Value) -> BdrResult<Entry> {
        let obj = value
            .as_object()
            .ok_or_else(|| BdrError::manifest("catalogue entry must be an object".to_string()))?;
        native::exact_fields(
            obj,
            &[
                "id",
                "family",
                "format",
                "path",
                "sha256",
                "content_label",
                "status",
                "provenance",
                "pending_source",
            ],
            "catalogue entry",
        )
        .map_err(|e| BdrError::manifest(e.message))?;
        let text = |field: &str| -> BdrResult<String> {
            obj.get(field)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| {
                    BdrError::manifest(format!("catalogue entry: `{field}` must be a string"))
                })
        };
        let opt_text = |field: &str| -> BdrResult<Option<String>> {
            match obj.get(field) {
                Some(Value::Null) => Ok(None),
                Some(v) => v.as_str().map(|s| Some(s.to_string())).ok_or_else(|| {
                    BdrError::manifest(format!(
                        "catalogue entry: `{field}` must be a string or null"
                    ))
                }),
                None => Ok(None),
            }
        };
        let entry = Entry {
            id: text("id")?,
            family: text("family")?,
            format: text("format")?,
            path: opt_text("path")?,
            sha256: opt_text("sha256")?,
            content_label: text("content_label")?,
            status: text("status")?,
            provenance: obj.get("provenance").cloned().unwrap_or(Value::Null),
            pending_source: opt_text("pending_source")?,
        };
        if !FAMILIES.contains(&entry.family.as_str()) {
            return Err(BdrError::manifest(format!(
                "catalogue entry `{}`: unknown family `{}`",
                entry.id, entry.family
            )));
        }
        match entry.status.as_str() {
            "enrolled" => {
                if entry.path.is_none() || entry.sha256.is_none() {
                    return Err(BdrError::manifest(format!(
                        "catalogue entry `{}`: enrolled entries carry path + sha256",
                        entry.id
                    )));
                }
            }
            "pending" => {
                if entry.pending_source.is_none() {
                    return Err(BdrError::manifest(format!(
                        "catalogue entry `{}`: pending entries name their source",
                        entry.id
                    )));
                }
            }
            other => {
                return Err(BdrError::manifest(format!(
                    "catalogue entry `{}`: unknown status `{other}`",
                    entry.id
                )));
            }
        }
        Ok(entry)
    }
}

pub struct Store {
    root: PathBuf,
    entries: Vec<Entry>,
}

pub struct EnrolOutcome {
    pub id: String,
    pub family: String,
    pub format: String,
    pub freeze_sha256: String,
    pub fulfilled_pending: bool,
}

/// One manifest freeze corrected by
/// [`Store::repair_freezes`]: the entry whose recorded
/// freeze disagreed with its document's computed freeze,
/// with both hashes named.
#[derive(Debug, Clone, PartialEq)]
pub struct FreezeRepair {
    pub id: String,
    pub recorded: String,
    pub computed: String,
}

/// One governed replacement by [`Store::replace`]: the
/// enrolled entry whose document was replaced, with the
/// recorded freeze before and after. `no_op` marks a
/// replacement whose document already froze to the
/// recorded freeze — nothing was written.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceOutcome {
    pub id: String,
    pub family: String,
    pub format: String,
    pub previous_freeze_sha256: String,
    pub freeze_sha256: String,
    pub no_op: bool,
}

/// Validate a document under its family's law; returns
/// (id, format, family). Clothing goes through the
/// garment reader (its `GTM-*` codes preserved), the
/// native families through `native.rs`.
pub fn validate_family_document(document: &Value) -> BdrResult<(String, String, String)> {
    let format = document
        .get("format")
        .and_then(Value::as_str)
        .ok_or_else(|| BdrError::field("document: `format` must be a string".to_string()))?
        .to_string();
    let family = native::family_of(&format)
        .ok_or_else(|| BdrError::format(format!("document: unknown format `{format}`")))?;
    match family {
        "clothing-build" => {
            let id = crate::buildfmt::validate(document)?;
            Ok((id, format, family.to_string()))
        }
        "clothing" => {
            let template = garment::Template::from_value(document)
                .map_err(|e| BdrError::new(e.code, e.message))?;
            Ok((template.id().to_string(), format, family.to_string()))
        }
        _ => {
            let doc = native::validate_document(document)?;
            Ok((doc.id, format, family.to_string()))
        }
    }
}

impl Store {
    /// Open the catalogue at `root`. A missing directory is
    /// created with an empty manifest; an existing
    /// directory without a readable manifest is a refusal
    /// (never silently reinitialized over someone's data).
    pub fn open(root: &Path) -> BdrResult<Store> {
        let manifest_path = root.join("catalogue.json");
        if !root.exists()
            || (!manifest_path.exists()
                && std::fs::read_dir(root).is_ok_and(|mut d| d.next().is_none()))
        {
            // Fresh catalogue: the directory is absent, or
            // present but empty. An existing directory with
            // content but no manifest falls through to the
            // refusal below — never initialize over data.
            std::fs::create_dir_all(root.join("templates")).map_err(|e| {
                BdrError::io(format!(
                    "cannot create catalogue at {}: {e}",
                    root.display()
                ))
            })?;
            let store = Store {
                root: root.to_path_buf(),
                entries: Vec::new(),
            };
            store.write_manifest()?;
            return Ok(store);
        }
        let text = std::fs::read_to_string(&manifest_path).map_err(|e| {
            BdrError::manifest(format!(
                "catalogue at {} has no readable catalogue.json: {e}",
                root.display()
            ))
        })?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| BdrError::manifest(format!("catalogue.json is not valid JSON: {e}")))?;
        let obj = value
            .as_object()
            .ok_or_else(|| BdrError::manifest("catalogue.json must be an object".to_string()))?;
        native::exact_fields(obj, &["format", "version", "entries"], "catalogue manifest")
            .map_err(|e| BdrError::manifest(e.message))?;
        if obj.get("format").and_then(Value::as_str) != Some(MANIFEST_FORMAT) {
            return Err(BdrError::manifest(format!(
                "catalogue.json: format must be `{MANIFEST_FORMAT}`"
            )));
        }
        let raw_entries = obj
            .get("entries")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                BdrError::manifest("catalogue.json: `entries` must be an array".to_string())
            })?;
        let mut entries = Vec::new();
        for raw in raw_entries {
            entries.push(Entry::from_value(raw)?);
        }
        Ok(Store {
            root: root.to_path_buf(),
            entries,
        })
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get_entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    fn manifest_value(&self) -> Value {
        let entries: Vec<Value> = self.entries.iter().map(Entry::to_value).collect();
        json!({"format": MANIFEST_FORMAT, "version": 1, "entries": entries})
    }

    fn write_manifest(&self) -> BdrResult<()> {
        let mut bytes = to_canonical_json(&self.manifest_value());
        bytes.push('\n');
        let tmp = self.root.join("catalogue.json.tmp");
        std::fs::write(&tmp, bytes.as_bytes())
            .map_err(|e| BdrError::io(format!("cannot write manifest: {e}")))?;
        std::fs::rename(&tmp, self.root.join("catalogue.json"))
            .map_err(|e| BdrError::io(format!("cannot replace manifest: {e}")))?;
        Ok(())
    }

    /// Fetch an enrolled document, freeze-verified against
    /// the manifest. Pending entries refuse by name.
    pub fn get_document(&self, id: &str) -> BdrResult<(Entry, Value)> {
        let entry = self
            .get_entry(id)
            .ok_or_else(|| BdrError::not_found(format!("no catalogue entry with id `{id}`")))?;
        if entry.status == "pending" {
            return Err(BdrError::pending(format!(
                "entry `{id}` is a pending enrolment; its source has not landed: {}",
                entry.pending_source.as_deref().unwrap_or("(unnamed)")
            )));
        }
        let path = self.root.join(entry.path.as_deref().unwrap_or_default());
        let text = std::fs::read_to_string(&path).map_err(|e| {
            BdrError::io(format!("entry `{id}`: cannot read {}: {e}", path.display()))
        })?;
        // Exact parse (see canonical::parse_exact): freeze
        // identity is computed over the true values, and
        // serde_json's float parser is one ulp off on some
        // 17-digit inputs.
        let document: Value = crate::canonical::parse_exact(&text).map_err(|e| {
            BdrError::freeze(format!(
                "entry `{id}`: stored document is not valid JSON: {e}"
            ))
        })?;
        let actual = native::freeze_of(&document);
        let expected = entry.sha256.as_deref().unwrap_or_default();
        if actual != expected {
            return Err(BdrError::freeze(format!(
                "entry `{id}`: freeze mismatch — manifest records {expected}, document computes {actual}"
            )));
        }
        Ok((entry.clone(), document))
    }

    /// The conformance census: every enrolled entry is
    /// read, freeze-verified, and validated under its
    /// family's law. Returns the report as a JSON value.
    pub fn validate_all(&self) -> Value {
        let mut failures: Vec<Value> = Vec::new();
        let mut checked = 0usize;
        let mut pending = 0usize;
        for entry in &self.entries {
            if entry.status == "pending" {
                pending += 1;
                continue;
            }
            checked += 1;
            match self.get_document(&entry.id) {
                Ok((_, document)) => {
                    if let Err(e) = validate_family_document(&document) {
                        failures
                            .push(json!({"id": entry.id, "code": e.code, "message": e.message}));
                    } else if native::is_instance_format(&entry.format)
                        && let Err(e) = self.validate_instance(&document)
                    {
                        failures
                            .push(json!({"id": entry.id, "code": e.code, "message": e.message}));
                    }
                }
                Err(e) => {
                    failures.push(json!({"id": entry.id, "code": e.code, "message": e.message}));
                }
            }
        }
        json!({
            "checked": checked,
            "pending": pending,
            "ok": failures.is_empty(),
            "failures": failures,
        })
    }

    /// Governed manifest freeze repair. The manifest is
    /// the report of record for each enrolled document's
    /// freeze; where a recorded freeze disagrees with the
    /// freeze the document on disk computes under the
    /// store's own law (`native::freeze_of` over the
    /// exact parse), one of the two sides is wrong, and
    /// this repair exists for the case where the document
    /// is artefact-true and the recorded freeze is not
    /// (e.g. a freeze computed by a foreign path — a hash
    /// of the written file rather than of the document).
    ///
    /// The repair is conservative by construction:
    /// - Every enrolled document is read by the store's
    ///   own path (exact parse) and must validate under
    ///   its family's law before its computed freeze may
    ///   be recorded; an unreadable or invalid document
    ///   refuses the whole repair by name, changing
    ///   nothing.
    /// - Only the `sha256` field of a mismatched entry
    ///   changes; documents are never written.
    /// - The manifest is rewritten through
    ///   `write_manifest`, the whole-catalogue census
    ///   re-runs, and any census failure rolls the
    ///   manifest and the in-memory entries back to
    ///   their pre-repair state (the enrolment rollback
    ///   shape).
    /// - A catalogue with no mismatches is a no-op: the
    ///   manifest is not rewritten.
    ///
    /// Returns the repairs made, in entry order, each
    /// naming the recorded and computed hashes.
    pub fn repair_freezes(&mut self) -> BdrResult<Vec<FreezeRepair>> {
        // Determination pass: compute every enrolled
        // entry's true freeze and validate its document.
        // Nothing is mutated in this pass, so a refusal
        // here leaves the catalogue exactly as found.
        let mut repairs: Vec<FreezeRepair> = Vec::new();
        for entry in &self.entries {
            if entry.status == "pending" {
                continue;
            }
            let path = self.root.join(entry.path.as_deref().unwrap_or_default());
            let text = std::fs::read_to_string(&path).map_err(|e| {
                BdrError::io(format!(
                    "entry `{}`: cannot read {}: {e}",
                    entry.id,
                    path.display()
                ))
            })?;
            let document: Value = crate::canonical::parse_exact(&text).map_err(|e| {
                BdrError::freeze(format!(
                    "entry `{}`: stored document is not valid JSON: {e}",
                    entry.id
                ))
            })?;
            validate_family_document(&document)?;
            let computed = native::freeze_of(&document);
            let recorded = entry.sha256.as_deref().unwrap_or_default();
            if computed != recorded {
                repairs.push(FreezeRepair {
                    id: entry.id.clone(),
                    recorded: recorded.to_string(),
                    computed,
                });
            }
        }
        if repairs.is_empty() {
            return Ok(repairs);
        }

        // Snapshot for rollback: manifest bytes and the
        // in-memory entries (the enrolment shape).
        let manifest_path = self.root.join("catalogue.json");
        let manifest_before = std::fs::read(&manifest_path).ok();
        let entries_before = self.entries.clone();

        for repair in &repairs {
            let entry = self
                .entries
                .iter_mut()
                .find(|e| e.id == repair.id)
                .expect("repair names an enrolled entry");
            entry.sha256 = Some(repair.computed.clone());
        }
        if let Err(e) = self.write_manifest() {
            self.entries = entries_before;
            if let Some(bytes) = &manifest_before {
                let _ = std::fs::write(&manifest_path, bytes);
            }
            return Err(e);
        }
        let census = self.validate_all();
        if census["ok"] != Value::Bool(true) {
            let first = census["failures"]
                .as_array()
                .and_then(|f| f.first())
                .cloned()
                .unwrap_or(Value::Null);
            self.entries = entries_before;
            if let Some(bytes) = &manifest_before {
                let _ = std::fs::write(&manifest_path, bytes);
            }
            return Err(BdrError::manifest(format!(
                "post-repair census failed; freeze repair rolled back: {first}"
            )));
        }
        Ok(repairs)
    }

    /// The relational pass for the instance kinds:
    /// resolve the document's `base_template` reference
    /// against the catalogue and validate the document
    /// against the enrolled base. Non-instance documents
    /// pass trivially. The base must exist, be enrolled
    /// (not a pending slot), be of the format the
    /// instance names, and freeze to exactly the hash
    /// the instance names — each failure refuses by
    /// name.
    pub fn validate_instance(&self, document: &Value) -> BdrResult<()> {
        let format = document
            .get("format")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !native::is_instance_format(format) {
            return Ok(());
        }
        if format == native::DRAMA_TEMPLATE_FORMAT {
            return self.validate_drama_instance(document);
        }
        if format == native::HAPTIC_FORMAT
            && document.get("kind").and_then(Value::as_str) == Some("structure")
        {
            // The haptics structure enrols against
            // nothing: it is the base its instances
            // name.
            return Ok(());
        }
        if format == native::GAME_DECLARATION_FORMAT
            && document.get("kind").and_then(Value::as_str) == Some("structure")
        {
            // The game-declaration structure enrols
            // against nothing: it is the base its
            // declarations name.
            return Ok(());
        }
        if format == native::DEVICE_PROFILE_FORMAT
            && document.get("kind").and_then(Value::as_str) == Some("structure")
        {
            // The device-profile structure enrols
            // against nothing: it is the base its
            // profiles name.
            return Ok(());
        }
        if format == native::DEVICE_PROFILE_2_FORMAT
            && document.get("kind").and_then(Value::as_str) == Some("structure")
        {
            // The device-profile revision's structure
            // enrols against nothing, on the same
            // terms: it is the base its profiles name.
            return Ok(());
        }
        let id = document
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let base_ref = document
            .get("base_template")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                BdrError::field(format!(
                    "instance `{id}`: missing `base_template` reference"
                ))
            })?;
        let base_id = base_ref
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let base_format = base_ref
            .get("format")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let base_sha = base_ref
            .get("sha256")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let entry = self.get_entry(base_id).ok_or_else(|| {
            BdrError::not_found(format!(
                "instance `{id}`: base template `{base_id}` is not enrolled — an instance enrols only against an already-enrolled structure"
            ))
        })?;
        if entry.status == "pending" {
            return Err(BdrError::pending(format!(
                "instance `{id}`: base template `{base_id}` is a pending enrolment; its source has not landed: {}",
                entry.pending_source.as_deref().unwrap_or("(unnamed)")
            )));
        }
        if entry.format != base_format {
            return Err(BdrError::field(format!(
                "instance `{id}`: base `{base_id}` is enrolled as `{}`, not `{base_format}`",
                entry.format
            )));
        }
        let recorded = entry.sha256.as_deref().unwrap_or_default();
        if recorded != base_sha {
            return Err(BdrError::freeze(format!(
                "instance `{id}`: base `{base_id}` freeze mismatch — document names {base_sha}, catalogue records {recorded}"
            )));
        }
        let (_, base_document) = self.get_document(base_id)?;
        native::validate_instance_against_base(document, &base_document)?;
        if format == native::GAME_DECLARATION_FORMAT {
            // The declaration's second relational pass:
            // its `game_profile` citation resolves
            // against the enrolled game-profile instance
            // under the same law as the base (absent
            // refuses by name, pending refuses by name,
            // a drifted freeze refuses by name), and
            // the binding law runs against the resolved
            // profile document.
            let citation = document
                .get("game_profile")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    BdrError::field(format!(
                        "declaration `{id}`: missing `game_profile` citation"
                    ))
                })?;
            let profile_id = citation
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let named_sha = citation
                .get("sha256")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let entry = self.get_entry(profile_id).ok_or_else(|| {
                BdrError::not_found(format!(
                    "declaration `{id}`: game profile `{profile_id}` is not enrolled — a declaration binds only an already-enrolled game profile"
                ))
            })?;
            if entry.status == "pending" {
                return Err(BdrError::pending(format!(
                    "declaration `{id}`: game profile `{profile_id}` is a pending enrolment; its source has not landed: {}",
                    entry.pending_source.as_deref().unwrap_or("(unnamed)")
                )));
            }
            if entry.format != native::HAPTIC_FORMAT {
                return Err(BdrError::field(format!(
                    "declaration `{id}`: game profile `{profile_id}` is enrolled as `{}`, not `{}`",
                    entry.format,
                    native::HAPTIC_FORMAT
                )));
            }
            let recorded = entry.sha256.as_deref().unwrap_or_default();
            if recorded != named_sha {
                return Err(BdrError::freeze(format!(
                    "declaration `{id}`: game profile `{profile_id}` freeze mismatch — document names {named_sha}, catalogue records {recorded}"
                )));
            }
            let (_, profile_document) = self.get_document(profile_id)?;
            native::validate_declaration_against_profile(document, &profile_document)?;
        }
        if format == "cookbook/1" {
            // The cookbook's second relational pass: its
            // declared `links[]` resolve against enrolled
            // link records under the same law as the base
            // (absent refuses by name, pending refuses by
            // name, a drifted freeze refuses by name), and
            // the per-step link + ache law runs against
            // the resolved link documents.
            let declared = document
                .get("links")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mut resolved: Vec<(String, Value)> = Vec::new();
            for link in &declared {
                let link_id = link.get("id").and_then(Value::as_str).unwrap_or_default();
                let named_sha = link
                    .get("sha256")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let entry = self.get_entry(link_id).ok_or_else(|| {
                    BdrError::not_found(format!(
                        "cookbook `{id}`: link `{link_id}` is not enrolled — a cookbook's links resolve only against already-enrolled link records"
                    ))
                })?;
                if entry.status == "pending" {
                    return Err(BdrError::pending(format!(
                        "cookbook `{id}`: link `{link_id}` is a pending enrolment; its source has not landed: {}",
                        entry.pending_source.as_deref().unwrap_or("(unnamed)")
                    )));
                }
                if entry.format != "link-record/1" {
                    return Err(BdrError::field(format!(
                        "cookbook `{id}`: link `{link_id}` is enrolled as `{}`, not `link-record/1`",
                        entry.format
                    )));
                }
                let recorded = entry.sha256.as_deref().unwrap_or_default();
                if recorded != named_sha {
                    return Err(BdrError::freeze(format!(
                        "cookbook `{id}`: link `{link_id}` freeze mismatch — document names {named_sha}, catalogue records {recorded}"
                    )));
                }
                let (_, link_document) = self.get_document(link_id)?;
                resolved.push((link_id.to_string(), link_document));
            }
            native::validate_cookbook_links(document, &resolved)?;
        }
        Ok(())
    }

    /// The drama family's relational pass: resolve the
    /// enrolled structure for the template's format and
    /// validate the document against it. The template
    /// names its base by content — the schema it
    /// embeds — so resolution scans the enrolled drama
    /// structures for the one whose `format_id` the
    /// document's format names. No enrolled structure
    /// refuses by name (`BDR-NOTFOUND`); a pending
    /// structure refuses by name (`BDR-PENDING`); the
    /// schema freeze equality and the episode field
    /// law run in `native.rs`.
    fn validate_drama_instance(&self, document: &Value) -> BdrResult<()> {
        let format = document
            .get("format")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let id = document
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let mut pending_structure: Option<&Entry> = None;
        for entry in &self.entries {
            if entry.format != native::DRAMA_STRUCTURE_FORMAT {
                continue;
            }
            if entry.status == "pending" {
                pending_structure = Some(entry);
                continue;
            }
            let (_, structure) = self.get_document(&entry.id)?;
            if structure.get("format_id").and_then(Value::as_str) == Some(format) {
                return native::validate_drama_against_structure(document, &structure);
            }
        }
        if let Some(entry) = pending_structure {
            return Err(BdrError::pending(format!(
                "drama template `{id}`: structure `{}` is a pending enrolment; its source has not landed: {}",
                entry.id,
                entry.pending_source.as_deref().unwrap_or("(unnamed)")
            )));
        }
        Err(BdrError::not_found(format!(
            "drama template `{id}`: no enrolled drama structure for `{format}` — a drama template enrols only against an already-enrolled structure"
        )))
    }

    /// Governed enrolment. See the module docs for the law.
    pub fn enrol(
        &mut self,
        document: &Value,
        content_label: &str,
        provenance: &Value,
    ) -> BdrResult<EnrolOutcome> {
        if !["nsfw", "nsfw-pure", "sfw"].contains(&content_label) {
            return Err(BdrError::label(format!(
                "content_label must be `nsfw`, `nsfw-pure`, or `sfw`, got `{content_label}`"
            )));
        }
        native::read_provenance(provenance, "enrolment")?;
        let (id, format, family) = validate_family_document(document)?;
        if native::is_instance_format(&format) {
            self.validate_instance(document)?;
        }
        let freeze = native::freeze_of(document);

        let mut fulfilled_pending = false;
        if let Some(existing) = self.get_entry(&id) {
            match existing.status.as_str() {
                "enrolled" => {
                    return Err(BdrError::duplicate(format!(
                        "an enrolled entry with id `{id}` already exists"
                    )));
                }
                "pending" => {
                    if existing.family != family {
                        return Err(BdrError::duplicate(format!(
                            "pending slot `{id}` is for family `{}`, not `{family}`",
                            existing.family
                        )));
                    }
                    fulfilled_pending = true;
                }
                _ => unreachable!("status checked at manifest read"),
            }
        }

        // Snapshot for rollback: manifest bytes, entries,
        // and any pre-existing document file.
        let manifest_path = self.root.join("catalogue.json");
        let manifest_before = std::fs::read(&manifest_path).ok();
        let entries_before = self.entries.clone();
        let rel_path = format!("templates/{id}.json");
        let file_path = self.root.join(&rel_path);
        let file_before = std::fs::read(&file_path).ok();

        let rollback = |store: &mut Store| {
            store.entries = entries_before.clone();
            if let Some(bytes) = &manifest_before {
                let _ = std::fs::write(&manifest_path, bytes);
            }
            match &file_before {
                Some(bytes) => {
                    let _ = std::fs::write(&file_path, bytes);
                }
                None => {
                    let _ = std::fs::remove_file(&file_path);
                }
            }
        };

        let mut bytes = to_canonical_json(document);
        bytes.push('\n');
        std::fs::create_dir_all(self.root.join("templates"))
            .and_then(|()| std::fs::write(&file_path, bytes.as_bytes()))
            .map_err(|e| BdrError::io(format!("cannot write template file: {e}")))?;
        let new_entry = Entry {
            id: id.clone(),
            family: family.clone(),
            format: format.clone(),
            path: Some(rel_path),
            sha256: Some(freeze.clone()),
            content_label: content_label.to_string(),
            status: "enrolled".to_string(),
            provenance: provenance.clone(),
            pending_source: None,
        };
        if fulfilled_pending {
            let slot = self
                .entries
                .iter_mut()
                .find(|e| e.id == id)
                .expect("pending slot present");
            *slot = new_entry;
        } else {
            self.entries.push(new_entry);
            self.entries.sort_by(|a, b| a.id.cmp(&b.id));
        }
        if let Err(e) = self.write_manifest() {
            rollback(self);
            return Err(e);
        }
        let census = self.validate_all();
        if census["ok"] != Value::Bool(true) {
            let first = census["failures"]
                .as_array()
                .and_then(|f| f.first())
                .cloned()
                .unwrap_or(Value::Null);
            rollback(self);
            return Err(BdrError::manifest(format!(
                "post-enrolment census failed; enrolment rolled back: {first}"
            )));
        }
        Ok(EnrolOutcome {
            id,
            family,
            format,
            freeze_sha256: freeze,
            fulfilled_pending,
        })
    }

    /// Governed replacement of an enrolled document. See
    /// the module docs for the store's law; replacement
    /// adds its own:
    ///
    /// - The document must validate under its family's
    ///   law and name an entry that is already enrolled.
    ///   A missing id refuses by name (`BDR-NOTFOUND`):
    ///   replacement governs standing content, and the
    ///   additive route for new content is enrolment. A
    ///   pending slot refuses by name (`BDR-PENDING`):
    ///   fulfilling a pending slot is enrolment's act.
    /// - The replacement may not move the cell: the
    ///   document's family and format must equal the
    ///   standing entry's, and the entry's path and Bloch
    ///   content label are preserved. Only the document,
    ///   its recorded freeze, and the entry's provenance
    ///   — the replacement act's own, held to the same
    ///   manifest-grade law as enrolment's — change.
    /// - A document that already freezes to the recorded
    ///   freeze is a no-op: nothing is written and the
    ///   outcome says so.
    /// - The write itself is enrolment's transaction
    ///   shape: snapshot manifest + entries + standing
    ///   file, write the canonical bytes, rewrite the
    ///   manifest, re-run the whole-catalogue census, and
    ///   roll everything back on any failure.
    pub fn replace(&mut self, document: &Value, provenance: &Value) -> BdrResult<ReplaceOutcome> {
        native::read_provenance(provenance, "replacement")?;
        let (id, format, family) = validate_family_document(document)?;
        if native::is_instance_format(&format) {
            self.validate_instance(document)?;
        }
        let freeze = native::freeze_of(document);
        let existing = self.get_entry(&id).ok_or_else(|| {
            BdrError::not_found(format!(
                "no catalogue entry with id `{id}` — replacement governs an enrolled cell; new content enrols"
            ))
        })?;
        if existing.status == "pending" {
            return Err(BdrError::pending(format!(
                "entry `{id}` is a pending enrolment; its source has not landed: {} — fulfilling a pending slot is enrolment's act, not replacement's",
                existing.pending_source.as_deref().unwrap_or("(unnamed)")
            )));
        }
        if existing.family != family || existing.format != format {
            return Err(BdrError::manifest(format!(
                "entry `{id}` is family `{}` / format `{}`; the replacement document is family `{family}` / format `{format}` — a replacement may not change a cell's identity",
                existing.family, existing.format
            )));
        }
        let previous_freeze = existing.sha256.clone().unwrap_or_default();
        if freeze == previous_freeze {
            return Ok(ReplaceOutcome {
                id,
                family,
                format,
                previous_freeze_sha256: previous_freeze,
                freeze_sha256: freeze,
                no_op: true,
            });
        }
        let rel_path = existing
            .path
            .clone()
            .unwrap_or_else(|| format!("templates/{id}.json"));

        // Snapshot for rollback: manifest bytes, entries,
        // and the standing document file (enrolment shape).
        let manifest_path = self.root.join("catalogue.json");
        let manifest_before = std::fs::read(&manifest_path).ok();
        let entries_before = self.entries.clone();
        let file_path = self.root.join(&rel_path);
        let file_before = std::fs::read(&file_path).ok();

        let rollback = |store: &mut Store| {
            store.entries = entries_before.clone();
            if let Some(bytes) = &manifest_before {
                let _ = std::fs::write(&manifest_path, bytes);
            }
            match &file_before {
                Some(bytes) => {
                    let _ = std::fs::write(&file_path, bytes);
                }
                None => {
                    let _ = std::fs::remove_file(&file_path);
                }
            }
        };

        let mut bytes = to_canonical_json(document);
        bytes.push('\n');
        std::fs::write(&file_path, bytes.as_bytes())
            .map_err(|e| BdrError::io(format!("cannot write template file: {e}")))?;
        let slot = self
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .expect("entry present");
        slot.sha256 = Some(freeze.clone());
        slot.provenance = provenance.clone();
        if let Err(e) = self.write_manifest() {
            rollback(self);
            return Err(e);
        }
        let census = self.validate_all();
        if census["ok"] != Value::Bool(true) {
            let first = census["failures"]
                .as_array()
                .and_then(|f| f.first())
                .cloned()
                .unwrap_or(Value::Null);
            rollback(self);
            return Err(BdrError::manifest(format!(
                "post-replacement census failed; replacement rolled back: {first}"
            )));
        }
        Ok(ReplaceOutcome {
            id,
            family,
            format,
            previous_freeze_sha256: previous_freeze,
            freeze_sha256: freeze,
            no_op: false,
        })
    }
}
