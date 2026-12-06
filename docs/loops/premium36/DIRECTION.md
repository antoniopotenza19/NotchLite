# Call panel: one graphite reading surface

The call panel uses the same opaque graphite surface for reading and setup. Its hierarchy comes from type, spacing and the meaning of each control. It does not imitate a transparent system material.

The reader keeps its 560×360 DIP footprint, with a 300×320 minimum. The answer remains first, the live transcript stays visible, and the complete original response can be selected and copied. Setup retains its 520×440 minimum. The frameless shell, drag/resize transactions and cancellation behavior are unchanged.

The setup changes are visible in three parts of the composition:

- The large raised source wrapper is removed. Source, language, warning and optional fields share 24 DIP outer edges.
- Source and field values use a 16 DIP regular system font. Labels remain at least 13 DIP, the scope warning uses 14 DIP, and the reader keeps its existing 18/17 DIP reading type. Optional fields use soft filled surfaces with moderate corners and a visible focus mark, rather than nested normal outlines.
- The footer has one primary accent. The explicit actions remain “Trascrivi” and “Trascrivi + AI”; Stop stays visible and enabled during listening or work. Import, Details and Stop use quieter text targets. The question toggle is subordinate metadata and keeps its native target size.

The palette stays graphite. No new framework, asset package, worker or animation timer is introduced. One additional native font resource follows the existing allocation and cleanup path. Native input, popup selection, source identity, permission gates and high-contrast fallback remain part of the component contract.

Compare before/after native fixtures with the same content. In addition to ordinary reader and setup states, check minimum setup size with long source names that differ only at the end, active/busy state, Details open and Stop focus. Verify exact source identity, locked setup fields, preserved reader size and complete raw selection after returning from setup. Hidden fixtures do not establish the desktop compositor's appearance or real keyboard/screen-reader behavior.
