### New

- The file tree works as a file manager: cut, copy and paste, duplicate, drag entries out to the desktop and back in, rename in place, select a range with Shift, and undo the tree's own changes.
- Folders and documents in the tree can be trashed, with a question before it, and a "Don't ask again" in the question turns it off in Settings.
- Text files open as plain text, and plugins can make a type editable: a plugin that contributes text files gets an editor, with its own language and its own completions.
- A code block can be left by pressing Enter twice; the row that turns it off is in Settings › Document.
- A phone and a tablet follow the system's text size: Small to Extra Large and Largest scale the words, icons, rows and spacing together, unless a step is picked in Settings › Appearance, where a phone and a tablet now offer "Follow the system" first.
- Plugins' scheduled jobs can post notifications that open the app at the right page, and a plugin can run a background host while the app is idle.

### Improved

- Textus 1.4.8 is merged: the file tree, text files, code completions, the phone and tablet size steps, group headings in a tab's menu, the tab count, the search headings, Magpie, provider addresses and the file watcher come from upstream.
- The tree's new file and folder commands sit in the row menu and the keyboard, where the menu bar has no room on a phone.
- The file watch follows one window's folder at a time, and a save over a file on Windows is treated as the app's own write.
- A pasted formula from an AI chat keeps its TeX, ODT export draws cell lines, a diagram can live in a document's first block, wide diagrams fit their column.
- The phone's settings pages keep the fork's cards and rows, with the new size and code-block rows in the same shapes.

### Fixed

- The tree's rows hold their 28px height at Medium and grow with the text's size past it, instead of the sticky folder headers drifting off the rows.
- The phone no longer double-scales text: the web view's zoom is off, and the page sizes the text itself.
- A picture's path completes from the folder while typing, and a file's menu inserts a link to it.

### Platform notes

- Built on Textus 1.4.8.
- The Android APK is a release build signed with the local debug key. The Windows setup is unsigned and has no updater signature. Both are test builds, not production releases.
- The collect plugin is not bundled into either installer; install `Skein-collect-0.7.3.textusplugin` separately.
