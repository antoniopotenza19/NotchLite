# Graphite appearance

The first visual increment covers the notch and its native pages. It does not apply wallpapers, Windows themes, docks or desktop widgets.

| Preset | Panel | Text | Accent |
|---|---|---|---|
| Original | Black `#000000` | White `#FFFFFF` | Original green |
| Graphite | Opaque graphite `#14171B` | Cool white `#F0F3F6` | Soft light blue `#ACC6DA` |
| Midnight | Deep blue `#11182D` | Lavender white `#F3F1FF` | Lavender `#BBA6FF` |
| Rose | Dark plum `#21181F` | Rosy white `#FFF2F7` | Pink `#F3A4C8` |

The direction follows the compact native interface: Segoe UI Variable Text for text, the Fluent icons already present, and the notch's grid and size unchanged. Cards and hover states derive from the same text colour. Secondary labels have 82% opacity and hints 68%, to make them more readable than in the base. All four presets are dark; a light theme would also require adapting badges, covers and mascot.

## Use

In Settings, the first row, **Appearance**, shows the selected preset. Each click moves to the next: Original, Graphite, Midnight, Rose and back to Original. The change is saved in settings.txt and applied to the pages and the panel without restarting modules already active. The [compact navigation](https://github.com/antoniopotenza19/NotchLite/blob/main/docs/MODERN-NAVIGATION.md) is new in 0.1.5.

The first start with a new data folder chooses Graphite. Existing configurations are kept: if appearance is missing or holds an unknown value, Original is used. The preset key alone does not change the module list or other preferences. An error in the preliminary read or in the write shows a message and is not presented as a successful save.

If the shell's later re-read fails, the app keeps the active configuration and waits for a future successful re-read; it does not enable the optional modules. At first start, a read error prevents continuing with an empty configuration. A valid file that is deliberately empty, on the other hand, keeps the original meaning of missing keys.

The selector keeps the mouse behaviour of the Settings grid. Keyboard navigation and UI Automation for the grid are still to be developed.

## Cost and limits

Four static palettes and a one-byte atomic selector. No added dependency, timer, worker, runtime image, blur pass or network request. Colour resolution does not read files and does not allocate memory. Graphics resources and the text format cache are reused.

An accent already captured by a queued notification keeps the colour it had when created. Emoji, covers, sports badges and mascot keep their colours. This is not Liquid Glass.

The tests check reading and cycling of the presets, preservation of settings, persistence failures and the contrast of the text tokens composited on the panel and on the hover card. The contrast of single tokens does not certify accessibility, animation shades, images or the whole interface.

The first checks of 0.1.5 were command-line only; its RAM was not measured. The 0.1.2 report remains historical. 0.1.11 separates contrast and geometry tests, a requested opening of the installed copy with a reading of its window bounds, and an idle UI measurement from visual rendering and mouse gestures still to be tested. No desktop automation or call capture is needed. The earlier image in the documentation remains an offline diagram, not a screenshot of the build.

## Call assistant panel — 0.1.24

The approved shape is a horizontal surface of **560×360 DIP**, with 28 DIP corners applied to the outline of the real window. The 56 DIP header holds status and actual language; two text areas without nested cards are separated by a line. The reading view shows **Answer** and **Stop**. Summarise, Export and translations were removed from the UI. Controls, size and close are in the header.

The font remains Segoe UI Variable Text, like the notch. Graphite body `#14171B`, text `#F0F3F6`, secondary `#ADB6C1`, accent `#ACC6DA`. Opaque editors on the same background; DWM material in the frame on supported systems, opaque fallback and Windows colours in high contrast. No new embedded browser, shader, downloaded font, blur thread or permanent animation.

The shape uses a GDI region of the same window. It is recreated only when size or DPI changes, with ownership handled. The Windows request for exclusion from captures is kept: [limits](SCREEN-PRIVACY.md).

### Using it

- Drag the header, also between monitors, keeping clear of the notch's strip.
- The size command offers normal/enlarged reading; the edges allow resizing. The minimum format is 300×320 DIP. **Esc** cancels the gesture.
- The three dots open **Controls**, temporarily at least 420×560 DIP. This does not rewrite the size or position of the reading view. If the usable area is not enough, move the panel to a larger screen.
- **Transcribe + AI** enables Answer/Ctrl+Caps; Transcribe leaves the AI off. Waiting, AI off and interrupted audio have explicit feedback. Stop is present.
- The selection stays when the text's prefix is unchanged, and it suspends following the tail. Replaced or cut text can clear the selection.

The notch at the top keeps the automatic shrinking of the previous cycle, opening on hover/click and the protections during editing or dragging. The 56 DIP pill variant shown among the studies is not implemented.

### Visual evidence

![Approved concept: fixed example data](design/call-capsule23/approved-concept.png)

This image is a concept drawn headless, not a screenshot of the program, and its labels are in Italian, as they were when it was approved. [Direction](design/call-capsule23/DIRECTION.md), [independent native review](design/call-capsule23/NATIVE-REVIEW.md). The UI is implemented and compiled; GDI/HRGN rendering, scrollbars, line spacing, focus, input, real DPI and sharing have not been observed on the desktop. No pixel-perfect fidelity or new RAM/CPU benchmark is claimed.

[Build, audio checks and limits](loops/capsule23/STATUS.md). The direction already chosen by the user was developed with the Design Team and the Emil Design Engineering guide, preserving the approved graphite palette.
