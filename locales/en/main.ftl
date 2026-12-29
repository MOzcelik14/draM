# draM. English UI Translations

app-title = draM. — Screenplay Editor
untitled-document = Untitled Screenplay

menu-file = File
menu-new = New
menu-open = Open...
menu-save = Save
menu-save-as = Save As...
menu-import-fountain = Import Fountain...
menu-export-fountain = Export Fountain...
menu-export-pdf = Export PDF...
menu-title-page = Title Page...
menu-edit = Edit
menu-undo = Undo
menu-redo = Redo
menu-settings = Settings

ui-language-label = UI Language:
ui-language-tr = Türkçe
ui-language-en = English

script-language-label = Script Language:
script-language-tr = Turkish (İÇ. / DIŞ.)
script-language-en = English (INT. / EXT.)

page-size-label = Page Size:
page-size-a4 = A4 (210 × 297 mm)
page-size-us-letter = US Letter (8.5 × 11 in)
show-scene-numbers = Show Scene Numbers

title-page-heading = Title Page
tp-title = Title
tp-credit = Credit
tp-author = Author
tp-source = Source
tp-draft-date = Draft Date
tp-contact = Contact
tp-copyright = Copyright
btn-close = Close

toolbar-element-type = Element Type:
elem-scene-heading = Scene Heading
elem-action = Action
elem-character = Character
elem-parenthetical = Parenthetical
elem-dialogue = Dialogue
elem-transition = Transition
elem-shot = Shot
elem-general = General
elem-centered = Centered
elem-lyrics = Lyrics
elem-page-break = Page Break
elem-section = Section
elem-synopsis = Synopsis
elem-note = Note

status-scenes-count = { $count ->
    [one] { $count } scene
   *[other] { $count } scenes
}
status-elements-count = { $count ->
    [one] { $count } line
   *[other] { $count } lines
}
status-pages-runtime = { $pages ->
    [one] { $pages } page (~{ $minutes } min)
   *[other] { $pages } pages (~{ $minutes } min)
}
status-saved = Saved
status-modified = Modified
status-hint-flow = Enter: Next element | Tab: Cycle type | Ctrl+1..8: Quick type | Ctrl+S: Save

error-open-failed = Could not open file: { $reason }
error-save-failed = Could not save file: { $reason }
error-pdf-failed = Could not export PDF: { $reason }

menu-import-fadein = Import Fade In...
menu-export-fadein = Export Fade In...
menu-print = Print...
menu-find-replace = Find / Replace...

nav-heading = Scene Navigator
nav-toggle = Navigator
nav-move-up = Up
nav-move-down = Down

print-dialog-title = Print
print-printer = Printer:
print-default-printer = System Default
print-copies = Copies:
print-page-range = Page Range (e.g. 1-5):
print-btn = Print
print-open-viewer = Open PDF in Default Viewer
print-success = Print job submitted.

find-label = Find:
replace-label = Replace:
find-case-sensitive = Case Sensitive
find-next-btn = Find Next
replace-btn = Replace
replace-all-btn = Replace All
find-no-match = No match found.

autocomplete-suggestions = Suggestions:

menu-import-fdx = Import Final Draft (.fdx)...
menu-export-fdx = Export Final Draft (.fdx)...

theme-label = Theme:
theme-dark = Dark
theme-light = Light
focus-mode-toggle = Focus Mode (F11)

notes-heading = Notes
notes-toggle = Notes
notes-add = + Add Note
notes-delete = Delete
notes-title-placeholder = Note title
notes-body-placeholder = Note body...

dual-dialogue-btn = Dual Dialogue
dual-left-badge = [DUAL LEFT]
dual-right-badge = [DUAL RIGHT]

revision-label = Revision:
rev-none = None
rev-blue = Blue
rev-pink = Pink
rev-yellow = Yellow
rev-green = Green

tab-format = Format
tab-characters = Characters
tab-locations = Locations
tab-notes = Notes
page-x-of-y = Page { $current } of { $total }
empty-list = No entries yet.

menu-view = View
menu-format = Format
menu-document = Document
menu-help = Help
menu-import = Import
menu-export = Export
menu-renumber-scenes = Renumber Scenes
menu-shortcuts = Keyboard Shortcuts...
shortcuts-title = Keyboard Shortcuts
shortcuts-body = Enter: Insert next element type
    Tab: Cycle current element type
    Ctrl+1..8: Select element type directly
    Ctrl+S: Save project
    Ctrl+Z / Ctrl+Y: Undo / Redo
    Ctrl+F: Find / Replace
    Ctrl+P: Print
    F11: Focus Mode

menu-about = About draM....
about-title = About draM.
about-version = Version { $version }
about-desc = Desktop screenplay writing application built for Turkish and English scripts.
about-suite = Part of the prisM. Suite.
about-license = License: MIT / Apache-2.0 | Font: Courier Prime (SIL OFL 1.1)

unsaved-title = Unsaved Changes
unsaved-message = You have unsaved changes. Do you want to save before closing?
btn-save-and-close = Save
btn-discard-close = Close Without Saving
btn-cancel = Cancel

recovery-title = Recovery File Found
recovery-message = An unsaved session from an unexpected exit was found. Would you like to recover it?
btn-recover = Recover
btn-discard-recovery = Discard

fmt-bold = Bold (Ctrl+B)
fmt-italic = Italic (Ctrl+I)
fmt-underline = Underline (Ctrl+U)

view-editor = Editor
view-beat-board = Index Cards
beat-board-title = Index Cards
beat-board-empty = No scene headings yet. Add a scene heading in the editor to get started.
beat-board-open = Open in Editor
beat-board-synopsis-placeholder = Add scene synopsis...
beat-board-move-prev = Move Earlier
beat-board-move-next = Move Later

rev-mode-toggle = Revision Mode
rev-mode-active = Revision: On
rev-clear-all = Clear Revisions

menu-reports = Script Reports...
reports-title = Script Reports
reports-summary = Total { $scenes } scenes · INT.: { $int } · EXT.: { $ext } · DAY: { $day } · NIGHT: { $night }
reports-tab-characters = Characters
reports-tab-locations = Locations
reports-col-name = Character
reports-col-lines = Blocks
reports-col-words = Words
reports-col-scenes = Scenes
reports-col-location = Location
reports-col-int-ext = INT./EXT.
reports-col-day-night = DAY/NIGHT
reports-export-csv = Export CSV...
reports-exported = Report exported to CSV.

menu-new-template = New from Template
template-feature = Feature Film
template-short = Short Film
template-series = TV Episode

menu-recent-files = Recent Files
menu-recent-empty = (No recent files)
menu-recent-clear = Clear List

tp-preview-heading = Live Preview

spellcheck-toggle = Spellcheck
spell-add-dict = Add to Dictionary
spell-no-suggestions = (No suggestions)

notes-attach-image = Attach Image...
notes-remove-image = Remove Image
notes-preview-title = Reference Image

welcome-greeting = Good to see you again.
welcome-subtitle = Ready for the next scene. Start from a template or pick up where you left off.
welcome-new-project = New Project
welcome-open-project = Open Existing Project
welcome-import-screenplay = Import Screenplay
welcome-templates-heading = Project Templates
welcome-template-feature-desc = Three-act structure with act breaks, scene headings, and action beats.
welcome-template-short-desc = Focused single-act format for festival and short-form scripts.
welcome-template-series-desc = Teaser and multi-act episodic layout built for television writers.
welcome-recent-heading = Recent Projects
welcome-recent-empty = Your recent scripts will appear here once you open or save a project.
welcome-recent-missing = Missing
welcome-recent-modified = Modified { $date }
welcome-recovery-banner = An unsaved recovery snapshot is available from your last session.
welcome-menu-hub = Project Hub...

# Scene locking & Script Sides
menu-lock-all-scenes = Lock All Scene Numbers
menu-unlock-all-scenes = Unlock All Scene Numbers
menu-export-sides = Export Script Sides (PDF)...
scene-number-heading = Scene Number
scene-lock-label = Lock
scene-lock-btn = Lock Scene Number
scene-unlock-btn = Unlock Scene Number
scene-omitted-label = Omitted
scene-omitted-badge = OMITTED
scene-omit-btn = Mark Scene as Omitted
scene-restore-btn = Restore Omitted Scene
scene-export-sides-btn = Export Sides for This Scene...
sides-dialog-title = Export Script Sides (PDF)
sides-dialog-desc = Select scenes or filter by character to produce a standalone PDF keeping original shooting-script scene numbers.
sides-character-filter = Character:
sides-all-characters = All Scenes
sides-select-all = Select All
sides-select-none = Select None
sides-include-title-page = Include Title Page
sides-selected-count = { $count } scene(s) selected
sides-export-btn = Export Sides PDF
sides-export-ok = Script Sides PDF exported.
sides-title-suffix-generic = SCRIPT SIDES
sides-title-suffix-character = SCRIPT SIDES — { $name }

# Snapshots & Diff
menu-snapshots = Snapshots & Diff...
snapshots-dialog-title = Draft Snapshots & Diff
snapshots-label-input = Snapshot name:
snapshots-label-hint = e.g. Draft 1
snapshots-create-btn = Save Snapshot
snapshots-only-changes = Show only changes
snapshots-list-heading = Saved Snapshots
snapshots-empty = No snapshots saved in this project yet.
snapshots-restore-btn = Restore
snapshots-delete-btn = Delete
snapshots-select-prompt = Select a snapshot on the left to compare against the current script.
snapshots-diff-stats = +{ $added } added · -{ $removed } removed · { $unchanged } unchanged
snapshots-no-changes = No differences between this snapshot and the current script.

# Character-Scene Matrix & Command Palette
reports-tab-matrix = Appearance Matrix
reports-col-scene = Scene
reports-matrix-empty = Add scenes and character dialogue to view the appearance matrix.
palette-title = Command Palette (Ctrl+K)
palette-hint = Search commands or scenes...
palette-cat-cmd = Command
palette-cat-scene = Scene
palette-toggle-theme = Toggle Dark / Light Theme
palette-no-results = No matching commands or scenes.

# Table Read Mode
view-table-read = Table Read Mode
table-read-title = Table Read
table-read-highlight-label = Highlight character:
table-read-highlight-none = None
table-read-size-label = Text size:
table-read-exit-btn = Back to Editor
