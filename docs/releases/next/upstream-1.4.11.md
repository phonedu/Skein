### New

- Textus AI's common writing actions are buttons: Polish, Shorten, Expand, Proofread, Summarize and Translate run from the AI panel, or from the right-click menu, on the selection or the whole document.
- Plugins can draw pictures and styled pages from a note's own pictures in their export formats; Database tables, footnotes and Markdown-only tree filters are in.
- Documents open in reading mode when **Settings › General › Open documents in reading mode** is on; a document you switch back to editing stays editable.
- View › Zoom steps through round percentages, and a pinch follows the fingers and settles once.

### Improved

- Textus 1.4.9–1.4.11 are merged: the plugin manifest is read in Rust, the settings and motion layers are rebuilt, the file tree watches the disk, window drag, pinch zoom, AI buttons and the playground come from upstream.
- The phone's settings now group Appearance, Editing and Textus AI under headings, with each card's rows showing only the page's name.
- Tables are as wide as they need, plugin blocks keep their bar and place while zooming, and slow drives and SMB folders list many rows at once.

### Fixed

- A named note with no text yet — only the `textus_id` front matter a save writes — opens to be written again instead of read-only with reading mode on.
- Text typed with an input method right after `**`, `*` or `~~` goes inside the marks; footnotes typed by hand keep their brackets.
- A chart does not redraw when a dialog opens; a table's grips stay over their column while it scrolls sideways.

### Platform notes

- Built on Textus 1.4.11 (fork `base-ui-settings`).
- The Android APK is a release build signed with the local debug key. The Windows setup is unsigned and has no updater signature. Both are test builds, not production releases.
- Plugins are not bundled into either installer; install them from `phonedu/skein-plugins` separately.
