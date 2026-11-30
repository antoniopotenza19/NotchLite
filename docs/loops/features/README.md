# Explicit call text tools

Original native Rust implementation; no external reel repository code or assets are included.

In the call reader, **Riepilogo** becomes available after Stop when retained text exists. It summarizes the complete retained buffer (at most 16 KiB), which can exclude earlier conversation. It never restarts capture or automatically saves a recap. **Traduci IT / Traduci EN** sends only the last completed transcript line (at most 2500 UTF-8 bytes) on explicit click. The original transcript and live suggestion stay visible; translations and recaps have separate headings.

These text requests use the same configured subscription text backend as suggestions, with a trusted task enum. Only one explicit text job runs at a time. Stop cancels it even with audio off. Close, settings changes, topology changes and a new call also revoke the job. A 90-second deadline bounds an unresponsive job. Its epoch and result sequence must match before publication. Text requests never activate audio, run tools, execute imported code, or follow links.

In **Controlli**, **Importa** opens a native file picker for a local regular TXT/MD/Markdown file. Network/UNC paths, unknown drives and reparse traversal are rejected. Reads stop after 2049 bytes; invalid UTF-8, unsupported control characters, empty files and inputs above 2048 bytes are rejected without truncation. The multiline context box previews imported text; the label shows the UTF-8 byte count. Importing does not send anything. The next explicit call/translation/summary action uses the previewed context. Editable context above the byte limit is rejected at submission.

**Esporta** opens the native save dialog with overwrite confirmation and writes UTF-8 TXT only to the chosen local regular file. It includes retained transcript and displayed text results. Nothing is persisted automatically. The native read-only text panes also support ordinary selection and Ctrl+C.

The provider diagnostics in Controlli use a native read-only multiline edit with vertical scrolling and keyboard focus. Provider changes preserve the reader's scroll position; this source change has not been checked through rendered desktop interaction.

The reader retains the graphite/glass rendering and resizing. A compact three-button text toolbar and explicit export share the existing native layout. Pure geometry tests cover minimum 300×480 DIP with conservative borders at multiple DPIs; file/limit/result tests do not open dialogs, access real call audio, create network requests, or require desktop interaction. Actual rendered readability and real call accuracy remain manual checks.

Integration prerequisite: the `call_ai::TextTask` / `Worker::start_task` backend must be integrated before compiling this branch. Baseline Graphify source hashes did not match this isolated worktree; relevant coordinator, overlay, geometry and worker callers were traced directly. Root runs the combined locked test/release checks and independent review.
