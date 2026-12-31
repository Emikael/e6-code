# The window

The only screen today: an empty window with the name "E6 Code" in the middle.

## How to get there

`just app open`. It is the first and only thing on screen.

## How to know it is right

| Command | Answer |
| --- | --- |
| `just app doctor` | `page: ready` |
| `just app run 'return document.title'` | `"E6 Code"` |
| `just app run 'return [...document.querySelectorAll("h1")].map(h => h.textContent)'` | `["E6 Code"]` |
| `just app run 'return [...document.fonts].map(f => f.family + ": " + f.status)'` | `["Instrument Sans: loaded"]` |

In the screenshot, the name is centered both ways on a plain background and nothing else shows. The background follows the appearance of macOS: pale blue-gray in light, near-black navy in dark.

## Gotchas

- The title bar lies over the page and hides its title, so the screenshot proves the name on the page, not the title of the window.
- There is nothing to click or type into yet.
