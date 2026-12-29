//! `dram-core`: UI-independent screenplay document model, undo/redo, and Turkish-aware text utilities.

#![forbid(unsafe_code)]

pub mod error;
pub mod model;
pub mod pagination;
pub mod reports;
pub mod snapshots;
pub mod spell;
pub mod templates;
pub mod text;
pub mod undo;

pub use error::CoreError;
pub use model::{
    Document, DocumentSettings, DualDialogueGroup, DualSide, Element, ElementType, InlineNote,
    InlineStyle, Metadata, Note, PageSize, RevisionMark, SceneNumber, ScriptDictionary,
    ScriptLanguage, TextRun, TitlePage,
};
pub use pagination::{
    paginate, LayoutProfile, LineAlign, PaginatedDocument, PaginatedLine, PaginatedPage,
};
pub use reports::{
    breakdown_to_csv, extract_script_sides, generate_breakdown, list_scenes_for_sides,
    CharacterReport, LocationReport, SceneSummary, ScriptBreakdown, SidesOptions,
};
pub use snapshots::{diff_elements, DiffKind, DiffLine, DiffSummary, DocumentSnapshot};
pub use spell::{BuiltinSpellChecker, NoopSpellChecker, SpellChecker};
pub use templates::{document_from_template, ProjectTemplate};
pub use undo::{EditCommand, UndoLimits, UndoManager};
