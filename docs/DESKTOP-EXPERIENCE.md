# The full desktop experience

Priority updated on 23 November 2026: the user's goal covers the Windows desktop as a whole, beyond the notch. The current preview does not deliver this transformation yet.

## Desired result

A coherent composition of top island, bottom bar, wallpaper, large clock and widgets. Colours, spacing, typography and behaviour must belong to the same preset. The public descriptions of [NotchPixel](https://notchpixel.com/) and its [update notes](https://notchpixel.com/updates) confirm taskbar, themes, widgets and animated wallpapers as features of the reference; they are not inherited automatically from Ada.

| Part | Status in NotchLite | Next observable result |
|---|---|---|
| Island/panel | Present; 0.1.3 adds three native palettes, checked only from the CLI | GUI check and coordination with the rest of the preset |
| Bottom bar/dock | To be implemented | Readable open and pinned apps; reliable restoration of the original taskbar |
| Clock and widgets on the desktop | 0.1.4: first optional clock, code prepared without running the GUI | Check visibility and resources; then custom position and other widgets |
| Coordinated wallpaper | To be implemented | Static preset with contrast suited to icons and widgets |
| Glass/transparency | To be implemented | Optional effect with measured cost |
| Animated wallpaper | To be implemented | Optional; paused when the desktop is not visible and during games |

## Two product profiles

**Light:** static wallpaper, clean composition, few widgets and updates only when needed. Being light does not call for an anonymous desktop: the visual work includes palette, typography, icons and proportions.

**Glass:** the same composition, with selectable transparency and effects. Video wallpapers and continuous blur have a separate budget and do not inherit the base notch's RAM results.

The user must be able to see the preview, apply a preset and restore the previous look. Actually applying a theme will be an explicit function of the interface; this document does not change the PC's desktop.

## Development order

1. Define a coherent preset and the appearance settings.
2. Add desktop clock and widgets, and a coordinated static wallpaper.
3. Build the bar/dock module with restoration and multiple monitors.
4. Add glass and animations, measuring their cost separately.

This phase comes before phone, streaming chat and other secondary integrations. Features already planned stay in the roadmap.

## Verification

Compare the same PC and the same configuration before and after each module: private memory and working set of all processes involved, GPU memory when available, CPU at rest and in use, behaviour in fullscreen, suspension and monitor removal. Record what is active. Do not promise that the whole desktop will cost as little as the notch alone.
