# Graphite appearance — 0.1.11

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

## Call panel and sizes

0.1.11 coordinates the call buttons, editors, labels and notch selection with opaque surfaces. The buttons keep their native name, focus and behaviour; focus uses a high-contrast accent. The notch reuses a single current geometry for body and border. No animation timers or resident workers are introduced.

In the call panel, **Ingrandisci** (Enlarge) offers 640×900 DIP and **Compatto** (Compact) 420×720 DIP, limited to the available space. The left edge, the bottom edge and the bottom-left corner allow custom sizes. The window stays anchored at the top right below the notch; with the dashboard open it leaves it at least 320 DIP. The size is kept in call-panel-size.json and saved only at the end of the gesture or on an explicit action, without reloading the modules. An error shows **Non salvato** (Not saved) and lets you retry.

Geometry, contrast and compilation are checked separately from visual rendering, focus, real dragging and resizing during a call. The current record is [iteration-12/VALIDATION.json](review/iteration-12/VALIDATION.json).

## Call panel 0.1.13

Lettura (Reading) and Controlli (Controls) separate the text from the configuration form. With Graphite the frame can use native DWM Acrylic (Windows 11 22621+, composition and transparency on, no high contrast or energy saver). The body under the text stays opaque; transparency is not applied to the whole window. The fallback is graphite. No new timer, worker or dependency. An accepted DWM request does not show the actual blur: visual rendering remains to be tested without using the desktop.
