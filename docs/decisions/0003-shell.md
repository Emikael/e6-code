# 0003: Shell choices

Status: proposed, awaiting the maintainer's approval. Task ENG-413, for [BD-002](../behaviour/BD-002-shell.md) version
1, released on `main` at `cc48812` with the design in `docs/design/`.

BD-002 asks for tools that are widely used and well documented. This slice adds no npm package. It adds three crates
as direct dependencies of the macOS build, all three already in the build through Tauri: objc2-app-kit and
objc2-foundation, the Rust bindings to AppKit and Foundation that Tauri's window library uses, and block2, for the one
callback macOS calls. The rest uses React, plain CSS, WebKit and Tauri. For the tests only, Tauri's `test` feature
gives its mock app, and objc2-app-kit's menu features let a test read the installed menu bar back from AppKit.

## Choices

| Choice | Proposal | Licence | Shipped or dev-only | Reason | Rejected alternative |
|---|---|---|---|---|---|
| The shared set of values, how it stays equal to the palette, and how styles use it | One style sheet, `src/theme/values.css`, of CSS custom properties named `--e6-` and the design's name, in four blocks: `:root` for what both appearances share (the 8 repository colours' fill and deep, the blurs, radii, fonts and type sizes of §5.3); `:root[data-appearance="dark"]` and `:root[data-appearance="light"]` for the colour roles of §5.2 and the glass values and glow opacity of §5.3; and `:root[data-transparency="reduced"]` (choice 6). `iris-soft` has one value for each background it sits on, so it becomes `--e6-iris-soft-on-base`, `-on-canvas`, `-on-surface` and `-on-raised`. The light shadow is violet-grey `#28285A` at 12% (the Manager's answer, 2026-12-04). Styles use the set only through `var()`. The core reads `bg-base` from the same file when it is compiled, for the window's own background ("No flash", below). **Kept equal:** `src/theme/values.test.ts` reads `docs/design/colour/palette.json` and checks every colour role in both themes and each repository colour's fill and deep against the set (criterion 1), and the §5.3 values against the numbers in the design. `src/theme/colour-scan.test.ts` fails on any colour value in the app's code, styles, `index.html`, the Rust core or its configs outside the set, and on a `var(--e6-…)` name the set doesn't have (criterion 2). | — (CSS) | Shipped; the tests are dev-only | Custom properties are the web's own way to share values, need no build step, and switch with one attribute on the root, which is how the appearance and Reduce Transparency change. One file that both the page and the core read means one place to change. The test reads the palette itself, so a new palette release fails it until the set follows. | Generating the style sheet from `palette.json` at build time: a generator to maintain, and the glass, blur, radius and type values are in the design's text, not in the palette, so half the set would still be written by hand. A TypeScript object of values: the style sheet and the core couldn't read it without a build step. |
| How styles are written | Plain CSS in two files that `src/main.tsx` imports, the shared set first, then `src/styles.css`. Class names of our own, named after the part of the shell they style: `shell`, `dock`, `dock-foot`, `dock-name`, `loop`, `content`, `glow` and `drag-strip`. States are data attributes: `data-appearance`, `data-transparency` and `data-dock`. Sizes are the numbers in the design's wording and tables (§3, §5.3, §6). The design's HTML mockups were not opened; one render was viewed, as the provenance note lists. Tests read the style sheets with a small reader of our own, `src/test-support/css.ts`, which gives each declaration with the blocks around it, because jsdom lays nothing out. | — (CSS, built by Vite) | Shipped | No library and no build step beyond what Vite does already. With about ten classes, nothing needs scoping yet. The shared set's names are the only vocabulary for values. | Tailwind CSS 4 (MIT): its utility classes carry values in class names and bring a palette of its own, which the colour test would then have to police. CSS Modules: scoping that this many classes don't need yet; a later slice can adopt them file by file. CSS-in-JS (styled-components, Emotion; MIT): a runtime library to style what plain CSS covers. |
| The narrow dock's width, and the switch at 1120 px | **82 px.** That is the dock's 14 px sides around a repository item's 30 px glyph and its 12 px side padding (§6, Dock · repository item: 14 + 12 + 30 + 12 + 14), so BD-004's glyph-only items fit without a change. The foot's 15 px side padding puts the Loop's centre 41 px from the dock's left edge in both widths, in line with the glyph's centre. **The switch:** `src/App.tsx` reads `window.innerWidth` and follows `resize`. Below 1120 it sets `data-dock="narrow"` on the shell, drops the name from the foot, and gives the foot the role of an image with "E6 Code" as its label and tooltip. From 1120 up it sets `data-dock="full"`, shows the name, and the Loop is decorative. The style sheet only reads the attribute. | — | Shipped | The switch changes what the foot says to VoiceOver, not only how it looks, and CSS can't add a label or a tooltip. One value, the attribute, then drives both the markup and the styles, and the tests set the width in jsdom (criterion 4). | A CSS media query at `max-width: 1119px` with the label always present: VoiceOver would read "E6 Code" twice in the full dock. A container query: the switch is on the window's width, not a container's. 72 px (the glyph and the item's padding only): the glyph would touch the dock's edges. |
| The default and minimum window sizes | Default content size **1280 × 800** points; minimum **600 × 400**, unchanged. `tauri.conf.json` and `src-tauri/src/window_place.rs` hold the numbers, and a test checks that they match. The rule from decision 0002 for fitting a size to a screen is unchanged: with no saved place, the window opens at the default size, kept within the main screen's work area, so a work area from 1120 to 1279 points wide gives a window as wide as it, and a wider one gives 1280 (criterion 12, tested on a work area exactly 1120 wide). This replaces decision 0002's 800 × 600 default; 0002 stays as approved. | — | Shipped | 1280 leaves room above the switch at 1120, so a small resize doesn't flip the dock. 1280 × 800 fits the work area of a 1440 × 900 screen, the size the design is drawn at, with the menu bar and the Dock. At 600 × 400 the narrow dock leaves the content 492 px (600 − 82 − 26), and nothing overlaps; BD-004 may raise the minimum. | 1440 × 900, the design's size: larger than that screen's work area, so it would always be cut down to fit. 1120 wide: the window would open right at the switch. A larger minimum now: BD-002 doesn't need it, and BD-004 knows its tabs' room. |
| The frame, the controls, the drag strips and the menus | **Frame:** `titleBarStyle: "Overlay"`, `hiddenTitle: true` and `trafficLightPosition` (20, 29) in `tauri.conf.json`. Measured on the running app, the controls' left edge sits at x and their top edge 9 px above y (y 20 gave 11 px, y 30 gave 21 px and y 29 gave 20 px; the Manager, 2026-12-04), so (20, 29) puts them 20 px from the window's left and top edges, as BD-002 asks. The window keeps the title "E6 Code", which the Window menu, Mission Control and VoiceOver read. **Drag strips:** two strips in the page, the dock's top 56 px (inside the dock, so it follows its width) and the window's top 28 px (last in the page, over the rest). A press with the main button calls Tauri's `startDragging`; the second press of a double-click calls the core's `title_bar_double_click` command, which reads macOS's `AppleActionOnDoubleClick` setting (and the older `AppleMiniaturizeOnDoubleClick` when it isn't set) at each double-click, and zooms, minimizes or does nothing. **Known limit:** no public macOS call for Fill was found, so under the "Fill" setting the window zooms, as under "Zoom", without the tiling margins (approved, 2026-12-04). The main window's only permission is `core:window:allow-start-dragging`. **Menus:** `src-tauri/src/menu.rs` lists the menus of BD-002 and builds each item as one of Tauri's standard items (`PredefinedMenuItem`), which do macOS's own action for it. Their keys are the menu library's defaults (muda 0.22.1). `Builder::menu` replaces the menu bar Tauri builds by default. The Window menu is built with Tauri's id for it (`WINDOW_SUBMENU_ID`), so Tauri makes it the app's windows menu once it has installed the menu bar, and macOS lists the window in it. macOS takes a windows menu only from the installed menu bar; set earlier, while the bar was being built, the call did nothing (found live under criterion 9; muda 0.22.1 and tauri 2.13.0 show why). `src-tauri/tests/native_menu.rs` builds the menu bar on Tauri's mock app, on the main thread, and reads back from AppKit the installed menus, their items and keys, and the windows menu. The page listens for no key, the core handles none, and no shortcut plugin is in the build; `src-tauri/tests/menu.rs` lists everything that could react to a key and checks each against the menu keys (criterion 6). | block2 0.6.2 (MIT) and objc2-foundation 0.3.2 (MIT), to read the setting | Shipped | The overlay style keeps macOS's own controls and runs the page to the top edge, as BD-002 asks; a hidden title isn't a missing one. Tauri's own drag region (`data-tauri-drag-region`) toggles zoom on any double-click whatever the macOS setting says (its script in tauri 2.13.0), so the strips call our command instead. Standard items behave, read and translate as in any Mac app, and listing every key reader in a test keeps the rule as later slices add shortcuts. | `titleBarStyle: "Transparent"`: the title bar stays and the page starts below it. A title bar drawn in the page with buttons of our own: not macOS's controls. `data-tauri-drag-region`: see Reason. tauri-plugin-global-shortcut (Apache-2.0 OR MIT): shortcuts outside the menus, which BD-002 forbids. Key listeners in the page: a shortcut that isn't a menu item. |
| Reading Reduce Motion and Reduce Transparency, and following changes | **Reduce Motion:** the page reads the `prefers-reduced-motion` media query, which WebKit answers from the macOS setting, at each appearance change (`src/theme/appearance.ts`). On, the change is instant; off, it crossfades for 200 ms with the View Transitions API (`document.startViewTransition`), and a style sheet rule under the same media query stops any crossfade that runs. So a change of the setting counts from the next theme change. No minimum macOS version is set: where the web view has no View Transitions, a theme change is instant, with no 200 ms crossfade (approved, 2026-12-04). `src/main.test.tsx` loads `src/main.tsx` with the view transition stubbed, and without one. **Reduce Transparency:** WebKit doesn't support the `prefers-reduced-transparency` media query, so the core reads `NSWorkspace`'s `accessibilityDisplayShouldReduceTransparency`. At start, the core's own plugin adds a script that runs before the page's scripts and sets `data-transparency="reduced"` on the page's root while the setting is on. While the app runs, an observer of `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification` reads the setting again on each change and runs the same script in the page (`src-tauri/src/transparency.rs`). Under the attribute, the shared set makes the panel's top, its bottom and the highlight `bg-surface`, the border `border-subtle`, and sets no shadow, no blur and no glow (the Manager's answer, 2026-12-04). | objc2-app-kit 0.3.2 (Zlib OR Apache-2.0 OR MIT), block2 0.6.2 (MIT), objc2-foundation 0.3.2 (MIT) | Shipped | Both follow a change while the app runs, so no restart is needed. The media query is the standard way for Reduce Motion and needs no code in the core. For Reduce Transparency, the system's own setting is the only source WebKit leaves; a script before the page's scripts means the first frame already follows it. | The `prefers-reduced-transparency` media query: WebKit doesn't support it (caniuse; WebKit bug 175497). Reading the setting once at start: a change would need a restart. Asking the core every few seconds: a delay and work for nothing. Swapping style sheets: the set would hold every value twice. |

## The rest of the shell

How the other parts of BD-002 are met, for review:

- **No flash.** The window starts hidden (decision 0002). Before it shows, and again each time the macOS appearance
  changes, the core paints the window's own background in the appearance's `bg-base`, read from the shared set when
  the core is compiled (`src-tauri/src/appearance.rs`), so the core holds no colour of its own. The page draws a
  vertical gradient from `bg-base` at the top to `bg-sunken` at the bottom (the Manager's answer, 2026-12-04).
- **The glow.** One Iris circle, 420 px across, whose centre sits 120 px in from the content column's top right corner
  (the Manager's answer: top right of the content column), blurred 90 px, at 55% in dark and 35% in light. The shell
  clips it at the window's edges; VoiceOver skips it. It doesn't move.
- **The content column** draws nothing: it is an empty main region with a 26 px right margin. jsdom can't lay out a
  page, so the tests pin the margin in the style sheet, not in a measured layout. Criterion 8's screenshots show it;
  the inspector's highlight of the main region is fine there (the Manager's answer).
- **The dock's foot.** The Loop at 24 px (`loop-mark.svg` in light, `loop-mark-on-dark.svg` in dark; both are in the
  page and the style sheet shows the right one, which a test checks with the style sheet applied in jsdom) and
  "E6 Code" in `text-primary`, 10 px apart. The design gives the
  dock's names 13.5/650 and doesn't size the foot's name; it is the body size, 13 px, at the same weight 650
  (`--e6-type-dock-foot-size` and `--e6-type-dock-foot-weight`).
- **A Mac app, not a web page.** In `src/styles.css` and `src/page-guards.ts`:
  - The page never scrolls or bounces as a whole: `overflow: hidden` and `overscroll-behavior: none` on the root.
    WKWebView's pinch zoom is off by default, and wry doesn't turn it on. ⌘-scroll is tried live (criterion 11).
  - Interface text can't be selected (`user-select: none`), and the pointer over it is the arrow.
  - In a release build, right-click shows no web page menu, except in a field the user types in, where the text menu
    stays. A development build keeps the web page menu, so Inspect Element stays at hand.
  - Images can't be dragged out (`-webkit-user-drag: none` and `draggable={false}`), and a drop is refused in every
    build.
  - The core's plugin (`src-tauri/src/shell.rs`) lets the window load only the page built into the app
    (`tauri://localhost`) and, in a development build only, the development server's page
    (`src-tauri/src/navigation.rs`). `src-tauri/tests/shell.rs` calls the plugin's hooks as Tauri does, on Tauri's
    mock app. No menu item has ⌘R or ⌘[.
  - The web inspector: Tauri's `devtools` feature is off and no window turns it on, so a release build has none; a
    test reads the app's manifest and the release config for both. Development builds keep it.
  - Images ship as files, never inlined as `data:` addresses (`assetsInlineLimit: 0` in `vite.config.ts`), because the
    content security policy, `default-src 'self'`, blocks those.

## Added during the build

- **The placeholder icon is retired.** `assets/icon-placeholder.png`, `scripts/make-placeholder-icon.ts` with its test,
  and `src-tauri/icons/` were made by the implementer for ENG-408. The bundle now uses the art's
  `tauri-icons/icon.icns` and `icon.png`, copied unchanged into `assets/tauri-icons/`. Decision 0001 and BD-000's
  provenance note stay unchanged as records (the Manager, 2026-12-04).
- **CI checks the built bundle.** A new step after `pnpm bundle` runs `scripts/check-bundle.ts`: the bundle's icon file
  is byte for byte the art's `icon.icns`, and neither the bundle nor the page it embeds holds a font file
  (criterion 3).
- **The main window's permission** changed from `core:app:allow-version` to `core:window:allow-start-dragging`. The
  page no longer shows the version; the About window does.
- **Overlay limit:** Tauri's configuration schema says a window with an overlay title bar can't be dragged while it
  isn't focused (tauri issue 4316), so the first press may only focus it. Tried live under criterion 9.
- **Development reloads:** the start script holds the Reduce Transparency value read when the app started. A reload,
  which only a development build allows, keeps that value until the setting next changes.

## Sources

- The design: [DIRECTION.md](../design/DIRECTION.md) §3, §5, §6, §7 and §8, `colour/palette.json`, and the art in
  `art/` with `art/SHA256SUMS`.
- Tauri's configuration schema, as published in `@tauri-apps/cli` 2.13 (`titleBarStyle`, `hiddenTitle`,
  `trafficLightPosition`, `devtools`), read from the package cache.
- How Tauri 2.13.0, tauri-utils 2.11.0, tauri-runtime-wry 2.13.0, wry 0.58.2, tao 0.38.0 and muda 0.22.1 carry out
  the frame, the window's config, its background, the drag region, the plugin hooks, the windows menu, the standard
  menu items and their keys; and the AppKit and Foundation bindings in objc2-app-kit 0.3.2, objc2-foundation 0.3.2
  and block2 0.6.2: their published source in the crate cache. The files and lines are in the
  [provenance note](../provenance/BD-002.md).
- `@tauri-apps/api` 2.13.0, Tauri's page library: its `startDragging` and its test mocks, read from the package store.
- Support for `prefers-reduced-transparency` in WebKit: a web search, whose results were caniuse, the web-features
  explorer, WebKit bug 175497 and MDN's page on the media feature.
- The versions and licences of block2, objc2-app-kit and objc2-foundation: `cargo metadata`, run offline on the
  crate cache.
