//! In-document draft snapshots and bounded LCS-based screenplay diffing.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::{Document, Element, ElementType};

/// Maximum number of trimmed-middle matrix cells (`old_mid * new_mid`) before falling back
/// to a linear diff to avoid excessive memory usage on very large scripts.
const MAX_LCS_CELLS: usize = 4_000_000;

/// A timestamped copy of a document's screenplay elements saved inside the `.dram` archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSnapshot {
    /// Unique snapshot identifier.
    pub id: Uuid,
    /// User-facing label (e.g., `"Draft 1"`, `"After Director Notes"`).
    pub label: String,
    /// UTC timestamp when the snapshot was created.
    pub created_at: DateTime<Utc>,
    /// Snapshot of all screenplay elements in order.
    pub elements: Vec<Element>,
}

impl DocumentSnapshot {
    /// Creates a new snapshot capturing the given elements.
    #[must_use]
    pub fn new(label: impl Into<String>, elements: Vec<Element>) -> Self {
        let trimmed = label.into().trim().to_string();
        let final_label = if trimmed.is_empty() {
            Utc::now().format("Snapshot %Y-%m-%d %H:%M").to_string()
        } else {
            trimmed
        };
        Self {
            id: Uuid::new_v4(),
            label: final_label,
            created_at: Utc::now(),
            elements,
        }
    }
}

/// Classification of a single line in a screenplay diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    /// Identical element type and plain text in both versions.
    Unchanged,
    /// Element added in the newer version.
    Added,
    /// Element removed from the older version.
    Removed,
}

/// A single line entry produced by [`diff_elements`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    /// Whether the element was unchanged, added, or removed.
    pub kind: DiffKind,
    /// Zero-based index in the older slice, when applicable.
    pub old_index: Option<usize>,
    /// Zero-based index in the newer slice, when applicable.
    pub new_index: Option<usize>,
    /// Screenplay element type.
    pub element_kind: ElementType,
    /// Plain text content of the element.
    pub text: String,
}

/// Summary and ordered line list produced by comparing two screenplay versions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DiffSummary {
    /// Count of added elements.
    pub added: usize,
    /// Count of removed elements.
    pub removed: usize,
    /// Count of unchanged elements.
    pub unchanged: usize,
    /// Ordered diff entries.
    pub lines: Vec<DiffLine>,
}

impl Document {
    /// Saves a snapshot of the current screenplay elements inside `self.snapshots`.
    /// Returns the new snapshot's [`Uuid`].
    pub fn create_snapshot(&mut self, label: impl Into<String>) -> Uuid {
        let snap = DocumentSnapshot::new(label, self.elements.clone());
        let id = snap.id;
        self.snapshots.push(snap);
        id
    }

    /// Removes a snapshot by ID. Returns `true` if a snapshot was removed.
    pub fn delete_snapshot(&mut self, id: Uuid) -> bool {
        let before = self.snapshots.len();
        self.snapshots.retain(|s| s.id != id);
        self.snapshots.len() != before
    }

    /// Restores screenplay elements from the snapshot with `id`.
    /// Returns `true` if the snapshot existed and was restored.
    pub fn restore_snapshot(&mut self, id: Uuid) -> bool {
        let Some(elements) = self
            .snapshots
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.elements.clone())
        else {
            return false;
        };
        self.elements = elements;
        true
    }
}

/// Computes an element-level diff between `old` and `new` screenplay element slices.
///
/// Compares both [`ElementType`] and plain text. Trims common prefixes and suffixes first,
/// then applies a bounded LCS table on the differing middle section.
#[must_use]
pub fn diff_elements(old: &[Element], new: &[Element]) -> DiffSummary {
    let old_keys: Vec<(ElementType, String)> =
        old.iter().map(|el| (el.kind, el.plain_text())).collect();
    let new_keys: Vec<(ElementType, String)> =
        new.iter().map(|el| (el.kind, el.plain_text())).collect();

    let mut prefix = 0usize;
    let min_len = old_keys.len().min(new_keys.len());
    while prefix < min_len && old_keys[prefix] == new_keys[prefix] {
        prefix += 1;
    }

    let mut suffix = 0usize;
    while suffix < (min_len - prefix)
        && old_keys[old_keys.len() - 1 - suffix] == new_keys[new_keys.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let old_mid_end = old_keys.len() - suffix;
    let new_mid_end = new_keys.len() - suffix;
    let old_mid = &old_keys[prefix..old_mid_end];
    let new_mid = &new_keys[prefix..new_mid_end];

    let mut summary = DiffSummary::default();

    for (i, (ek, text)) in old_keys[..prefix].iter().enumerate() {
        summary.unchanged += 1;
        summary.lines.push(DiffLine {
            kind: DiffKind::Unchanged,
            old_index: Some(i),
            new_index: Some(i),
            element_kind: *ek,
            text: text.clone(),
        });
    }

    let m = old_mid.len();
    let n = new_mid.len();

    if m == 0 && n == 0 {
        // Nothing in middle section.
    } else if m.saturating_mul(n) > MAX_LCS_CELLS {
        // Linear fallback for extremely large diffs.
        for (i, (ek, text)) in old_mid.iter().enumerate() {
            summary.removed += 1;
            summary.lines.push(DiffLine {
                kind: DiffKind::Removed,
                old_index: Some(prefix + i),
                new_index: None,
                element_kind: *ek,
                text: text.clone(),
            });
        }
        for (j, (ek, text)) in new_mid.iter().enumerate() {
            summary.added += 1;
            summary.lines.push(DiffLine {
                kind: DiffKind::Added,
                old_index: None,
                new_index: Some(prefix + j),
                element_kind: *ek,
                text: text.clone(),
            });
        }
    } else {
        let cols = n + 1;
        let mut dp = vec![0u32; (m + 1) * cols];
        for i in (0..m).rev() {
            for j in (0..n).rev() {
                dp[i * cols + j] = if old_mid[i] == new_mid[j] {
                    dp[(i + 1) * cols + (j + 1)] + 1
                } else {
                    dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)])
                };
            }
        }

        let mut i = 0usize;
        let mut j = 0usize;
        while i < m && j < n {
            if old_mid[i] == new_mid[j] {
                summary.unchanged += 1;
                summary.lines.push(DiffLine {
                    kind: DiffKind::Unchanged,
                    old_index: Some(prefix + i),
                    new_index: Some(prefix + j),
                    element_kind: old_mid[i].0,
                    text: old_mid[i].1.clone(),
                });
                i += 1;
                j += 1;
            } else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
                summary.removed += 1;
                summary.lines.push(DiffLine {
                    kind: DiffKind::Removed,
                    old_index: Some(prefix + i),
                    new_index: None,
                    element_kind: old_mid[i].0,
                    text: old_mid[i].1.clone(),
                });
                i += 1;
            } else {
                summary.added += 1;
                summary.lines.push(DiffLine {
                    kind: DiffKind::Added,
                    old_index: None,
                    new_index: Some(prefix + j),
                    element_kind: new_mid[j].0,
                    text: new_mid[j].1.clone(),
                });
                j += 1;
            }
        }
        while i < m {
            summary.removed += 1;
            summary.lines.push(DiffLine {
                kind: DiffKind::Removed,
                old_index: Some(prefix + i),
                new_index: None,
                element_kind: old_mid[i].0,
                text: old_mid[i].1.clone(),
            });
            i += 1;
        }
        while j < n {
            summary.added += 1;
            summary.lines.push(DiffLine {
                kind: DiffKind::Added,
                old_index: None,
                new_index: Some(prefix + j),
                element_kind: new_mid[j].0,
                text: new_mid[j].1.clone(),
            });
            j += 1;
        }
    }

    for k in 0..suffix {
        let old_idx = old_mid_end + k;
        let new_idx = new_mid_end + k;
        summary.unchanged += 1;
        summary.lines.push(DiffLine {
            kind: DiffKind::Unchanged,
            old_index: Some(old_idx),
            new_index: Some(new_idx),
            element_kind: old_keys[old_idx].0,
            text: old_keys[old_idx].1.clone(),
        });
    }

    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ScriptLanguage;

    #[test]
    fn snapshot_create_restore_and_delete_round_trip() {
        let mut doc = Document::new(ScriptLanguage::Tr);
        doc.elements = vec![
            Element::new(ElementType::SceneHeading, "İÇ. EV - GÜN"),
            Element::new(ElementType::Action, "İlk sahne."),
        ];
        let snap_id = doc.create_snapshot("Taslak 1");
        assert_eq!(doc.snapshots.len(), 1);
        assert_eq!(doc.snapshots[0].label, "Taslak 1");

        doc.elements
            .push(Element::new(ElementType::Action, "Yeni eklenen satır."));
        assert_eq!(doc.elements.len(), 3);

        assert!(doc.restore_snapshot(snap_id));
        assert_eq!(doc.elements.len(), 2);

        assert!(doc.delete_snapshot(snap_id));
        assert!(doc.snapshots.is_empty());
    }

    #[test]
    fn diff_elements_detects_added_removed_and_kind_change() {
        let old = vec![
            Element::new(ElementType::SceneHeading, "İÇ. KAFE - GÜN"),
            Element::new(ElementType::Action, "Ali oturur."),
            Element::new(ElementType::Action, "Çay içer."),
        ];
        let new = vec![
            Element::new(ElementType::SceneHeading, "İÇ. KAFE - GÜN"),
            Element::new(ElementType::Action, "Ali hızlıca oturur."),
            Element::new(ElementType::Dialogue, "Çay içer."),
            Element::new(ElementType::Action, "Saat bakar."),
        ];

        let diff = diff_elements(&old, &new);
        assert_eq!(diff.unchanged, 1);
        assert_eq!(diff.removed, 2);
        assert_eq!(diff.added, 3);
        assert!(diff
            .lines
            .iter()
            .any(|l| l.kind == DiffKind::Removed && l.text == "Ali oturur."));
        assert!(diff
            .lines
            .iter()
            .any(|l| l.kind == DiffKind::Added && l.text == "Saat bakar."));
    }

    #[test]
    fn diff_elements_identical_docs_have_zero_changes() {
        let els = vec![
            Element::new(ElementType::SceneHeading, "INT. ROOM - DAY"),
            Element::new(ElementType::Action, "Quiet."),
        ];
        let diff = diff_elements(&els, &els);
        assert_eq!(diff.added, 0);
        assert_eq!(diff.removed, 0);
        assert_eq!(diff.unchanged, 2);
    }
}
