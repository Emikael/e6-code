# E6 Code art (factory), export 1

Status: Designer, 2026-12-01 (ENG-403); the on-dark Loop, the icon's eye and the menu bar template
updated on 2026-12-10. Static files only. Every file's SHA-256 is in `SHA256SUMS`. Colours are from
`../colour/` and `../DIRECTION.md` §5.2.

**Approved on 2026-12-01:**
- **By the maintainer:**
  - the Loop body and pupil in `#18191f`
  - one production icon (no dev or preview tiles, no tile colour variants)
  - a new installer background
  - a Visor export with 7 new preset colours
- **In the same clean-up approval:** 8 new automatic hue colours, 8 resting faces, the new in-app tile
  (`loop/loop-tile.svg`), and the idle pose only. New look, blink and surprise poses come later, designed fresh.
- **By Security, as E6's own:** the on-dark eye socket `#0e0f13` (replaced on 2026-12-10 by the ink rim, below), and
  the "E6 Code" title text.

**Decided by the maintainer on 2026-12-10:** on dark, the Loop keeps the light eye inside an ink rim (no
socket), and the menu bar template has no pupil dot.

**Avatar moods** come from the factory's run states:
- `running`: Setting up, Running
- `asking`: Waiting for you
- `blocked`: Failed
- `finished`: Finished
- `resting`: Queued, Stopped, no task

| Folder | What it is | How it is used |
|---|---|---|
| `loop/` | The Loop mark, idle pose: `loop-mark.svg` (for light backgrounds), `loop-mark-on-dark.svg`, `loop-tile.svg` (the in-app tile, 256 canvas), `loop-outline-3d.svg` (one outline with the eye socket as a hole, for a later 3D scene) | In-app logo and empty states. Other poses (look, blink, surprise) come with the factory motion spec |
| `icon/` | The app icon. `app-icon.icon` is the Icon Composer project (layers: body, rim, sclera, iris, pupil, glint; light, dark, tinted and clear appearances; the ink rim shows where the body is light, in dark and tinted). `app-icon-source-1024.png` is the macOS render with the safe-area margin. `app-icon-full-1024.png` is the full tile. `sizes/` holds 16 to 512 px. `app-icon-flat.svg` is a flat vector version | `app-icon-source-1024.png` is the input for `tauri icon` (a square PNG with transparency, per Tauri's docs) |
| `tauri-icons/` | `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.icns`, `icon.ico`: the default list in Tauri's icon docs. Plus `icon.png` (512) | `bundle.icon` in the Tauri config, or regenerate them with `tauri icon` from the source PNG |
| `menubar/` | Menu bar template: black on transparent, 18 px and 36 px, plus SVG. The eye is an open hole with no pupil dot, so it reads the same on a light and a dark bar | A tray icon with "icon as template" on; macOS tints it |
| `installer/` | Installer window background for Tauri's default layout: 660×400, the app at (180, 170), Applications at (480, 170). PNG at 1x and 2x, and the SVG | `bundle.macOS.dmg.background` takes `dmg-background.png` (the setting accepts PNG, JPG or GIF); keep the default window size and positions |
| `visor/` | Agent avatars: `shapes/` (8 heads), `accessories/` (antenna, ears, earmuffs, tuft), `faces/` (8 resting faces), `moods/` (running, asking, blocked, finished, resting), `small/` (the 16 to 24 px variant of each head), `colours.json` (7 presets, 8 automatic hues, the rules), `sheet.html` | Reference art for the factory Visor spec. The head colour is a parameter; the files use the preset "lagoon" |
| `preview/` | `visor-sheet.png`, `installer-mock.png` (the background with the icon and a stand-in folder) | Review only |

## Colours in the art
- **Loop:** body and pupil `#18191f` (the factory ink), paper tile `#f3f2ed` (gradient `#f7f6f2` to `#e2e1dc` in the
  icon), white sclera, Iris `#655ce4`. On dark: a paper body, and the same eye inside an ink `#18191f` rim.
- **Visor presets:**

  | Preset | Hex |
  |---|---|
  | graphite | `#5e636f` |
  | clay | `#c3704f` |
  | moss | `#77954d` |
  | lagoon | `#2b9191` |
  | denim | `#4479a9` |
  | plum | `#954e87` |
  | ochre | `#c49548` |

- **Visor automatic hues** (OKLCH hue angles): 15, 50, 85, 130, 175, 215, 250, 325. None is within 25° of Iris. The
  head colour rule is in `colours.json`.
- **Visor names:** the colour of an agent's name keeps the head's hue and chroma. Its OKLCH lightness is at least 0.72
  in dark and at most 0.48 in light.
  - Every preset and hue passes 4.5:1 on the factory backgrounds (sunken, base, canvas, surface, raised, hover) and on
    every selection wash. Lowest: 5.25:1 in dark, 4.78:1 in light.
  - Not checked: pressed controls and the status tints, where names are not placed.

## Checks run
- **Hashes:** none of the files has the same SHA-256 as any file in E6's earlier brand export.
- **Content search:** a search of every SVG, JSON and HTML file for the earlier product name, the earlier logo colours,
  and the earlier Visor presets and hue colours found none.
- **Colour distances** (ΔE, OKLab × 100):
  - Closest pair of Visor colours: ochre and hue 50, at 6.9.
  - Closest to Iris: denim, at 13.1.
- **Rendered and checked by eye:** the icon at 1024, 32 and 16 px; the tile; the flat icon; both marks; the menu bar
  template (transparent); the installer mock; the Visor sheet.
- **Not checked:**
  - how the icon looks in the Dock and Finder
  - Finder's labels over the installer background in dark mode
  - a real Tauri build
